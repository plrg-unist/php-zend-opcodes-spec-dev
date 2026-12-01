#ifdef HAVE_CONFIG_H
#include "config.h"
#endif

#include "opcodes.h"
#include "SAPI.h"
#include "ext/standard/php_string.h"
#include "main/fopen_wrappers.h"
#include "main/php_open_temporary_file.h"
#include "main/php_variables.h"

static zend_op_array *(*previous_compile_file)(zend_file_handle *, int);
static int (*previous_cli_activate)(void);
static void (*previous_cli_register_variables)(zval *);
static char script_filename[] = "/test.php";
ZEND_TLS bool fixed_script_path;

PHP_INI_BEGIN()
    PHP_INI_ENTRY("zend_opcodes.output", "", PHP_INI_SYSTEM, NULL)
    PHP_INI_ENTRY("zend_opcodes.load", "0", PHP_INI_SYSTEM, NULL)
PHP_INI_END()

static bool load_listing(const char *path)
{
    const char *suffix = strrchr(path, '.');
    return zend_ini_bool_literal("zend_opcodes.load") || (suffix && strcmp(suffix, ".zop") == 0);
}

static int activate_cli(void)
{
#if defined(ZTS) && defined(COMPILE_DL_ZEND_OPCODES)
    ZEND_TSRMLS_CACHE_UPDATE();
#endif
    int status = previous_cli_activate();
    char **argv = SG(request_info).argv;
    const char *output = zend_ini_string_literal("zend_opcodes.output");
    fixed_script_path = status == SUCCESS && SG(request_info).argc > 0 && argv
        && (load_listing(argv[0]) || (output && *output && getenv("ZEND_OPCODES_TEST_PROFILE")));
    if (fixed_script_path) {
        /* The CLI has opened the input. PHP builds $argv from this array next. */
        argv[0] = script_filename;
    }
    return status;
}

static void register_cli_variables(zval *vars)
{
    previous_cli_register_variables(vars);
    if (fixed_script_path) {
        php_register_variable("PHP_SELF", script_filename, vars);
        php_register_variable("SCRIPT_NAME", script_filename, vars);
        php_register_variable("SCRIPT_FILENAME", script_filename, vars);
        php_register_variable("PATH_TRANSLATED", script_filename, vars);
    }
}

static void write_listing(const char *destination, zend_string *input, zend_string *listing)
{
    char path[MAXPATHLEN], source[MAXPATHLEN];
    if (!expand_filepath(destination, path) || php_check_open_basedir(path)) {
        zend_error_noreturn(E_COMPILE_ERROR, "Cannot write opcode listing to %s", destination);
    }
    if (expand_filepath(ZSTR_VAL(input), source) && strcmp(path, source) == 0) {
        zend_error_noreturn(E_COMPILE_ERROR, "Opcode listing path is also the input file: %s", path);
    }
    char directory[MAXPATHLEN];
    memcpy(directory, path, strlen(path) + 1);
    php_dirname(directory, strlen(directory));
    zend_string *temporary = NULL;
    FILE *fp = php_open_temporary_file(directory, ".zend-opcodes-", &temporary);
    if (!fp) {
        zend_error_noreturn(E_COMPILE_ERROR, "Cannot create opcode listing in %s", directory);
    }
    bool ok = fwrite(ZSTR_VAL(listing), 1, ZSTR_LEN(listing), fp) == ZSTR_LEN(listing);
    if (fclose(fp) != 0 || !ok || VCWD_RENAME(ZSTR_VAL(temporary), path) != 0) {
        VCWD_UNLINK(ZSTR_VAL(temporary));
        zend_string_release(temporary);
        zend_error_noreturn(E_COMPILE_ERROR, "Cannot write opcode listing to %s", path);
    }
    zend_string_release(temporary);
}

static zend_op_array *compile_unit(zend_file_handle *file, int type)
{
    if (!file->primary_script) {
        return previous_compile_file(file, type);
    }
    const char *output = zend_ini_string_literal("zend_opcodes.output");
    bool load = load_listing(ZSTR_VAL(file->filename));
    if (!load && (!output || !*output)) {
        return previous_compile_file(file, type);
    }
    if (fixed_script_path || load) {
        if (file->opened_path) {
            /* The CLI may already have registered the physical path of the main script. */
            zend_hash_del(&EG(included_files), file->opened_path);
            zend_string_release(file->opened_path);
        }
        file->opened_path = zend_string_init(script_filename, sizeof(script_filename) - 1, false);
    }
    uint32_t functions_start = CG(function_table)->nNumUsed;
    uint32_t classes_start = CG(class_table)->nNumUsed;
    uint8_t autoglobals_before = zo_armed_autoglobals();
    zend_op_array *main;
    if (load) {
        char *contents;
        size_t length;
        if (zend_stream_fixup(file, &contents, &length) == FAILURE) {
            zend_error_noreturn(E_COMPILE_ERROR, "Cannot read opcode listing %s", ZSTR_VAL(file->filename));
        }
        HashTable *bindings = zend_new_array(0);
        HashTable *deferred_bindings = zend_new_array(0);
        zo_reader r = {.p = contents, .end = contents + length, .path = file->filename,
            .line = 1, .array_bindings = bindings, .deferred_array_bindings = deferred_bindings};
        zend_try {
            main = zo_load_unit(&r, file->opened_path);
        } zend_catch {
            zend_array_release(bindings);
            zend_array_release(deferred_bindings);
            zend_bailout();
        } zend_end_try();
        zend_array_release(bindings);
        zend_array_release(deferred_bindings);
    } else {
        main = previous_compile_file(file, type);
    }
    if (main && output && *output) {
        smart_str listing = {0};
        zo_print_unit(&listing, main, functions_start, classes_start, autoglobals_before);
        write_listing(output, file->filename, listing.s);
        smart_str_free(&listing);
    }
    return main;
}

PHP_MINIT_FUNCTION(zend_opcodes)
{
    REGISTER_INI_ENTRIES();
    if (strcmp(sapi_module.name, "cli") == 0) {
        previous_cli_activate = sapi_module.activate;
        previous_cli_register_variables = sapi_module.register_server_variables;
        sapi_module.activate = activate_cli;
        sapi_module.register_server_variables = register_cli_variables;
    }
    return SUCCESS;
}

PHP_MSHUTDOWN_FUNCTION(zend_opcodes)
{
    if (sapi_module.activate == activate_cli) {
        sapi_module.activate = previous_cli_activate;
    }
    if (sapi_module.register_server_variables == register_cli_variables) {
        sapi_module.register_server_variables = previous_cli_register_variables;
    }
    UNREGISTER_INI_ENTRIES();
    return SUCCESS;
}

PHP_RINIT_FUNCTION(zend_opcodes)
{
#if defined(ZTS) && defined(COMPILE_DL_ZEND_OPCODES)
    ZEND_TSRMLS_CACHE_UPDATE();
#endif
    if (strcmp(sapi_module.name, "cli") == 0) {
        previous_compile_file = zend_compile_file;
        zend_compile_file = compile_unit;
    }
    return SUCCESS;
}

PHP_RSHUTDOWN_FUNCTION(zend_opcodes)
{
    zo_restore_constants();
    if (zend_compile_file == compile_unit) {
        zend_compile_file = previous_compile_file;
    }
    return SUCCESS;
}

zend_module_entry zend_opcodes_module_entry = {
    STANDARD_MODULE_HEADER,
    "zend_opcodes", NULL,
    PHP_MINIT(zend_opcodes), PHP_MSHUTDOWN(zend_opcodes),
    PHP_RINIT(zend_opcodes), PHP_RSHUTDOWN(zend_opcodes),
    NULL, NO_VERSION_YET, NO_MODULE_GLOBALS, zo_release_immutable_asts, STANDARD_MODULE_PROPERTIES_EX
};

#ifdef COMPILE_DL_ZEND_OPCODES
#ifdef ZTS
ZEND_TSRMLS_CACHE_DEFINE()
#endif
ZEND_GET_MODULE(zend_opcodes)
#endif
