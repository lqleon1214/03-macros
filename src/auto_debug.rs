use darling::{ast::Data, FromDeriveInput, FromField};
use proc_macro2::TokenStream;
use syn::DeriveInput;
use quote::quote;

#[derive(Debug, FromDeriveInput)]
#[darling(attributes(debug))]
struct AutoDebugInfo {
    ident: syn::Ident,
    generics: syn::Generics,
    data: Data<(), AutoDebugFieldsInfo>,
}

#[allow(unused)]
#[derive(Debug, FromField)]
#[darling(attributes(debug))]
struct AutoDebugFieldsInfo {
    ident: Option<syn::Ident>,
    #[darling(default)]
    skip: bool,
}


pub(crate) fn process_auto_debug(input: DeriveInput) -> TokenStream{
    let AutoDebugInfo{
        ident,
        generics,
        data: Data::Struct(fields),
    } = AutoDebugInfo::from_derive_input(&input).unwrap() else {
        panic!("AutoDebug only works on structs");
    };
    println!("{:#?}", fields);

    // format!("Struct { field1: {:?}, field2: {:?}}", self.field1, self.field2)
    // format!("Struct({:?}, {:?})", self.field1, self.field2)

    let mut fmt_str = vec![];
    let mut fmt_args = vec![];

    for (idx, field) in fields.iter().enumerate() {
        if field.skip {
            continue;
        }
        let ident = field.ident.as_ref();

        fmt_str.push(format!("{}: {{:?}}", ident));
        fmt_args.push(quote! {
            &self.#ident,
        });
    }

    let fields = fields.iter().filter_map(|field| {
        let ident = field.ident.as_ref().unwrap();
        if field.skip{
            None
        } else {
            Some(quote! {
                stringify!(#ident), &self.#ident,
            })
        }
    });
    quote!{
        impl ::core::fmt::Debug for #ident # generics {
            #[inline]
            fn fmt(&self, f: &mut ::core::fmt::Formatter) -> ::core::fmt::Result {
                format!(
                    concat!(stringify!(#ident), " {{", #(#fields),*" }}"),
                )
            }
        }
    }
}