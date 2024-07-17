mod enum_from;
mod enum_from_darling;
mod auto_deref;
mod auto_debug;

// proc macro crate
use proc_macro::TokenStream;
use enum_from::process_enum_from;
use enum_from_darling::process_enum_from_darling;
use auto_deref::process_auto_deref;
use auto_debug::process_auto_debug;
use syn::DeriveInput;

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

#[proc_macro_derive(AutoDeref, attributes(deref))]
pub fn derive_auto_deref(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    println!("{:#?}", input);
    process_auto_deref(input).into()
}

#[proc_macro_derive(AutoDebug, attributes(debug))]
pub fn derive_auto_debug(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    // println!("{:#?}", input);
    process_auto_debug(input).into()
}