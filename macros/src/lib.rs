use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, Expr, ExprLit, Lit};

#[proc_macro_attribute]
pub fn validated_query(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input_fn = parse_macro_input!(item as ItemFn);

    let fn_name = &input_fn.sig.ident;
    let fn_inputs = &input_fn.sig.inputs;
    let fn_output = &input_fn.sig.output;
    let fn_block = &input_fn.block;

    // Extract SQL query from function body
    let sql_query = find_sql_query(fn_block);

    // Validate SQL (basic check for now)
    if let Some(query) = &sql_query {
        validate_sql(query);
    }

    // Generate the same function (for now)
    let expanded = quote! {
        pub async fn #fn_name(#fn_inputs) #fn_output {
            #fn_block
        }
    };

    TokenStream::from(expanded)
}

fn find_sql_query(block: &syn::Block) -> Option<String> {
    // Walk through statements looking for string literals
    for stmt in &block.stmts {
        if let syn::Stmt::Local(local) = stmt {
            if let Some(init) = &local.init {
                if let Expr::Call(call) = &*init.expr {
                    // Look for sqlx::query_as calls
                    if let Some(arg) = call.args.first() {
                        if let Expr::Lit(ExprLit { lit: Lit::Str(lit_str), .. }) = arg {
                            return Some(lit_str.value());
                        }
                    }
                }
            }
        }
    }
    None
}

fn validate_sql(query: &str) {
    println!("cargo:warning=Validating SQL: {}", query);
    
    // Basic validation: check for common SQL keywords
    let query_upper = query.to_uppercase();

    if !query_upper.contains("SELECT") &&
        !query_upper.contains("INSERT") &&
        !query_upper.contains("UPDATE") &&
        !query_upper.contains("DELETE") {
        panic!("SQL query must contain SELECT, INSERT, UPDATE, or DELETE");
    }

    // Check for basic syntax issues
    if query.trim().is_empty() {
        panic!("SQL query cannot be empty");
    }

    println!("cargo:warning=✓ SQL validation passed");
}