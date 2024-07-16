use darling::{ast::Data, FromDeriveInput, FromField, FromMeta};
use proc_macro2::TokenStream;
use syn::{Data, DeriveInput};
use quote::quote;

#[derive(Debug, FromDeriveInput)]
#[darling(attributes(deref))]
struct AutoDerefInfo {
    ident: syn::Ident,
    generics: syn::Generics,
    data: Data<(), AutoDerefFieldsInfo>,
    // attrs: Vec<syn::Attribute>,
    #[darling(default)]
    mutable: bool,
    #[darling(default)]
    field: Option<syn::Ident>,
}


#[allow(unused)]
#[derive(Debug, FromField)]
struct AutoDerefFieldsInfo {
    ident: Option<syn::Ident>,
    ty: syn::Type,
    // attrs: Vec<syn::Attribute>,
}

pub(crate) fn process_auto_deref(input: DeriveInput) -> TokenStream{
    let AutoDerefInfo{
        ident,
        generics,
        data: Data::Struct(fields),
        mutable,
        field
    } = AutoDerefInfo::from_derive_input(&input).unwrap() else {
        panic!("AutoDeref only works on struct");
    };
    if let Some(field) = field {
        let ty = match fields.iter().find(|f| f.ident.unwrap() == field) {
            Some(f) => &f.ty,
            None => panic!("field {:?} not found in the data structure", field),
        };
    } else {
        
    }

    quote!{

    }
}


pub(crate) fn process_auto_debug(_input: DeriveInput) -> TokenStream{
    quote!{}
}