use heck::ToUpperCamelCase;
use proc_macro::TokenStream;
use quote::quote;
use syn::{
    Block, FnArg, FnModifiers, GenericArgument, Ident, ItemFn, Pat, TraitItemFn, Type,
    parse_macro_input, parse_quote,
};

use syn::parse::{Parse, ParseStream};
use syn::{Attribute, Signature, Token, Visibility};

struct NoBodyFn {
    attrs: Vec<Attribute>,
    vis: Visibility,
    sig: Signature,
}

impl Parse for NoBodyFn {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let vis = input.parse()?;
        let sig = input.parse()?;
        input.parse::<Token![;]>()?;

        Ok(Self { attrs, vis, sig })
    }
}

#[proc_macro_attribute]
pub fn rpc(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut func = parse_macro_input!(item as NoBodyFn);

    let args = func.sig.inputs.iter();

    let Some(args_with_serde) = args
        .map(|arg| match arg {
            FnArg::Typed(pat_type)
                if check_type(&pat_type.ty)
                    && let Pat::Ident(pat_ident) = &*pat_type.pat =>
            {
                let ident = &pat_ident.ident;

                Some(quote!(::serde_json::to_value(#ident)?))
            }
            _ => None,
        })
        .collect::<Option<Vec<_>>>()
    else {
        panic!("Arguments must be i64, f64, f32, String, bool or Vec");
    };

    match &mut func.sig.output {
        syn::ReturnType::Type(_, ty) if check_type(ty) => {
            *ty = Box::new(parse_quote!(Result<#ty, ::librtdbg::error::Error>))
        }
        _ => panic!("Return type must be i64, f64, f32, String, bool or Vec"),
    }

    let rpc_ident = func.sig.ident.clone();

    let rpc_ident_upper_camel_case = rpc_ident.to_string().to_upper_camel_case();

    let rpc_trait_ident = Ident::new(&rpc_ident_upper_camel_case, rpc_ident.span());

    let rpc_name = rpc_ident.to_string();

    let new_block_trait: Block = parse_quote!({
        let ret = self.agent.call_rpc(self.script_id, #rpc_name.to_string(), vec![#(#args_with_serde),*])?;

        Ok(::serde_json::from_value(ret)?)
    });

    func.sig.inputs.insert(0, parse_quote!(&self));

    let trait_func_def = TraitItemFn {
        attrs: func.attrs,
        modifiers: FnModifiers::default(),
        sig: func.sig,
        default: None,
        semi_token: Some(Default::default()),
    };

    let mut trait_func_impl = trait_func_def.clone();

    trait_func_impl.default = Some(new_block_trait);
    trait_func_impl.semi_token = None;

    quote! {
        pub trait #rpc_trait_ident {
            #trait_func_def
        }

        impl #rpc_trait_ident for ::librtdbg::agent::Script {
            #trait_func_impl
        }

    }
    .into()
}

fn check_type(ty: &Type) -> bool {
    match ty {
        Type::Path(path) => path.path.segments.last().is_some_and(|s| {
            matches!(
                &*s.ident.to_string(),
                "String" | "Vec" | "f64" | "f32" | "i64" | "bool"
            ) && match s.arguments {
                syn::PathArguments::AngleBracketed(ref parameter)
                    if let Some(first_arg) = parameter.args.first()
                        && let GenericArgument::Type(ty) = first_arg =>
                {
                    check_type(ty)
                }
                syn::PathArguments::None => true,
                _ => false,
            }
        }),
        _ => false,
    }
}
