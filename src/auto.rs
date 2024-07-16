use darling::{ast::Data, FromDeriveInput, FromField};
use proc_macro2::TokenStream;
use syn::{Data, DeriveInput};
use quote::quote;

#[derive(Debug, FromDeriveInput)]
struct AutoDerefInfo {
    ident: syn::Ident,
    generics: syn::Generics,
    data: Data<(), FieldsInfo>,
}


#[derive(Debug, FromField)]
struct FieldsInfo {
    ident: Option<syn::Ident>,
    ty: syn::Type,
    attrs: Vec<syn::Attribute>,
}

pub(crate) fn process_auto_deref(input: DeriveInput) -> TokenStream{
    let AutoDerefInfo {
        ident,
        generics,
        data: Data::Struct(fields),
    } = AutoDerefInfo::from_derive_input(&input).unwrap() else {
        panic!("AutoDerfe only works on structs");
    };

    quote!{}
}


pub(crate) fn process_auto_debug(input: DeriveInput) -> TokenStream{
    quote!{}
}