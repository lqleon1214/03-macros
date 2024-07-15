mod enum_from;
mod enum_from_darling;
// proc macro crate
use proc_macro::TokenStream;
use enum_from::process_enum_from;
use enum_from_darling::process_enum_from_darling;

/// for enum, we'd like to generate From impls for each variant
#[proc_macro_derive(EnumForm)]
pub fn derive_enum_form(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    // println!("{:#?}", input);
    process_enum_from(input).into()
    // quote return proce-macro2 TokenStream so we need to convert it to TokenStream
}

#[proc_macro_derive(EnumFormDarling)]
pub fn derive_enum_form_darling(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    // println!("{:#?}", input);
    process_enum_from_darling(input).into()
}