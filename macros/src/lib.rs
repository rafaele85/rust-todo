use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn, LitStr};

#[proc_macro_attribute]
pub fn validated_query(_attr: TokenStream, item: TokenStream) -> TokenStream {
    // Parse the function that the macro is attached to
    let input_fn = parse_macro_input!(item as ItemFn);

    // Extract the function's components
    let fn_name = &input_fn.sig.ident;
    let fn_inputs = &input_fn.sig.inputs;
    let fn_output = &input_fn.sig.output;
    let fn_block = &input_fn.block;

    // For now, just pass through the function unchanged
    let expanded = quote! {
        pub async fn #fn_name(#fn_inputs) #fn_output {
            #fn_block
        }
    };

    TokenStream::from(expanded)
}