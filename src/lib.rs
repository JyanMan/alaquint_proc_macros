extern crate proc_macro;
use proc_macro::TokenStream;
use quote::quote;
use syn::parse_macro_input;
// use convert_case::ccase;
use heck::ToSnakeCase;


#[proc_macro_derive(RequestMsg, attributes(request))]
pub fn derive_request_msg(input: TokenStream) -> TokenStream {
    const STRUCT_PREFIX: &str = "Req";

    let ast = parse_macro_input!(input as syn::DeriveInput);

    let struct_name = &ast.ident;

    let mut variant_names_snake: Vec<syn::Ident> = vec![];
    let mut variant_names: Vec<syn::Ident> = vec![];
    let mut response_types: Vec<syn::Ident> = vec![];
    
    if let syn::Data::Enum(data_enum) = ast.data {
        for variant in &data_enum.variants {
            for attr in &variant.attrs {

                // look for attribute request
                if !attr.path().is_ident("request") {
                    continue
                }

                // store enum variant name in snake case and original Camel
                let variant_name = variant.ident.clone();
                let mut new_variant_name = variant_name.to_string();
                new_variant_name.push_str(STRUCT_PREFIX);
                variant_names.push(variant_name);
                variant_names_snake.push(syn::Ident::new(
                    new_variant_name.as_str(),
                    variant.ident.span())
                );

                // store variant sender type within...
                // aka response type #[request(response = sender_type)]
                let _ = attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("response") {
                        let value = meta.value()?; // Get the = part
                        if let syn::Type::Path(ty) = value.parse()? {
                            // for seg in &ty.path.segments[0] {
                            let seg = &ty.path.segments[0];
                            response_types.push(seg.ident.clone());
                        }
                    }
                    Ok(())
                });
            }
        }
    }
    let generated = quote! {
        #[allow(nonstandard_style, non_snake_case)]
        impl #struct_name {
            #(
                pub fn #variant_names_snake()
                    -> (#struct_name, ::tokio::sync::oneshot::Receiver<#response_types>)
                {
                    let (tx, rx) = tokio::sync::oneshot::channel::<#response_types>();
                    let msg = #struct_name::#variant_names{reply: tx};
                    // let _ = ch_cont.message::<#struct_name>(#struct_name::#variant_names{reply: tx}).await;
                    (msg, rx)
                    // match rx.await {
                    //    Ok(res) => Ok(res),
                    //    Err(e) => {
                    //         Err(std::io::Error::new(io::ErrorKind::Other, e.to_string()))
                    //     }
                    // }
                    // Ok(())
                    // println!("Hello, Macro! My name is {}!", stringify!(#name));
                }
            )*
        }
    };

    // let generated = quote! {
    //     impl #struct_name {
    //         #(
    //             pub async fn #variant_names_snake(ch_cont: &ChannelContainer)
    //                 -> std::io::Result<#response_types>
    //             {
    //                 use tokio;
    //                 let (tx, rx) = tokio::sync::oneshot::channel();
    //                 let _ = ch_cont.message::<#struct_name>(#struct_name::#variant_names{reply: tx}).await;
    //                 match rx.await {
    //                    Ok(res) => Ok(res),
    //                    Err(e) => {
    //                         Err(std::io::Error::new(io::ErrorKind::Other, e.to_string()))
    //                     }
    //                 }
    //                 // Ok(())
    //                 // println!("Hello, Macro! My name is {}!", stringify!(#name));
    //             }
    //         )*
    //     }
    // };
    eprintln!("GENERATED CODE:\n {}!", generated);
    TokenStream::from(generated)
}
