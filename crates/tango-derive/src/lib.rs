//! The `ShapedRecord` derive behind the typed records in [`makegov-tango`](https://docs.rs/makegov-tango).
//!
//! It exists for `makegov-tango` and makes no API promise of its own.

use proc_macro2::TokenStream;
use quote::{quote, ToTokens};
use syn::ext::IdentExt;
use syn::{Data, DeriveInput, Error, Field, Fields, Ident, LitStr, Path, Result, Token, Type};

/// Attributes that only steer serialization, so decoding passes over them.
const SERIALIZE_ONLY: [&str; 3] = ["skip_serializing_if", "serialize_with", "skip_serializing"];

/// Derives a `serde::Deserialize` that decodes a JSON object one field at a time, so a value that doesn't fit its field can't fail the record.
///
/// Each field decodes its key's value with its own deserializer: the `deserialize_with` function it names, else its type's `Deserialize`.
///
/// A value that fails to decode leaves the field at its `Default` and lands under its JSON key in the `#[serde(flatten)]` field, beside every key no field reads.
///
/// The derived impl fails only when the input is not an object.
///
/// The struct takes named fields and no generics. Every field is `#[serde(default)]` but one, the `#[serde(flatten)]` field, a `Default + Extend<(String, Value)>`.
///
/// Field attributes read: `default`, `flatten`, `rename = "…"`, and `deserialize_with = "…"`.
///
/// The serialization-only `skip_serializing_if`, `serialize_with`, and `skip_serializing` are passed over; any other `#[serde]` attribute is a compile error.
///
/// The generated code names `::serde` and `::serde_json`, so the deriving crate depends on both.
#[proc_macro_derive(ShapedRecord, attributes(serde))]
pub fn derive_shaped_record(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);
    expand(&input)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

/// A field of the deriving struct, as its `#[serde]` attributes describe decoding it.
struct FieldSpec<'a> {
    ident: &'a Ident,
    ty: &'a Type,
    key: String,
    default: bool,
    deserialize_with: Option<Path>,
    flatten: bool,
}

impl<'a> FieldSpec<'a> {
    fn parse(field: &'a Field) -> Result<Self> {
        let Some(ident) = field.ident.as_ref() else {
            return Err(Error::new_spanned(field, "ShapedRecord needs named fields"));
        };
        let mut spec = FieldSpec {
            ident,
            ty: &field.ty,
            key: ident.unraw().to_string(),
            default: false,
            deserialize_with: None,
            flatten: false,
        };
        let mut renamed = false;
        for attr in field.attrs.iter().filter(|a| a.path().is_ident("serde")) {
            attr.parse_nested_meta(|meta| {
                let name = &meta.path;
                if name.is_ident("default") {
                    if meta.input.peek(Token![=]) {
                        return Err(meta.error(
                            "ShapedRecord takes a bare `default`: a missing or mistyped value falls back to `Default::default()`",
                        ));
                    }
                    spec.default = true;
                } else if name.is_ident("flatten") {
                    spec.flatten = true;
                } else if name.is_ident("rename") {
                    spec.key = meta.value()?.parse::<LitStr>()?.value();
                    renamed = true;
                } else if name.is_ident("deserialize_with") {
                    spec.deserialize_with = Some(meta.value()?.parse::<LitStr>()?.parse()?);
                } else if SERIALIZE_ONLY.iter().any(|attr| name.is_ident(attr)) {
                    if meta.input.peek(Token![=]) {
                        meta.value()?.parse::<LitStr>()?;
                    }
                } else {
                    return Err(meta.error(format!(
                        "ShapedRecord does not support `#[serde({})]`",
                        name.to_token_stream()
                    )));
                }
                Ok(())
            })?;
        }
        if spec.flatten && (renamed || spec.deserialize_with.is_some()) {
            return Err(Error::new_spanned(
                ident,
                "the `#[serde(flatten)]` field takes no `rename` or `deserialize_with`",
            ));
        }
        Ok(spec)
    }
}

/// Splits the fields into the flatten field and the rest, checking the rules [`derive_shaped_record`] documents.
fn split<'s, 'a>(
    name: &Ident,
    specs: &'s [FieldSpec<'a>],
) -> Result<(&'s FieldSpec<'a>, Vec<&'s FieldSpec<'a>>)> {
    let mut extra = None;
    let mut fields = Vec::new();
    for spec in specs {
        if spec.flatten {
            if extra.replace(spec).is_some() {
                return Err(Error::new_spanned(
                    spec.ident,
                    "ShapedRecord takes one `#[serde(flatten)]` field",
                ));
            }
            continue;
        }
        if !spec.default {
            return Err(Error::new_spanned(
                spec.ident,
                "every ShapedRecord field takes `#[serde(default)]`, the value a missing or mistyped key falls back to",
            ));
        }
        if fields.iter().any(|f: &&FieldSpec| f.key == spec.key) {
            return Err(Error::new_spanned(
                spec.ident,
                format!("two fields read the key `{}`", spec.key),
            ));
        }
        fields.push(spec);
    }
    let extra = extra.ok_or_else(|| {
        Error::new_spanned(
            name,
            "ShapedRecord needs a `#[serde(flatten)]` field to hold the keys no field reads",
        )
    })?;
    Ok((extra, fields))
}

fn expand(input: &DeriveInput) -> Result<TokenStream> {
    if !input.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &input.generics,
            "ShapedRecord does not support generic structs",
        ));
    }
    if let Some(attr) = input.attrs.iter().find(|a| a.path().is_ident("serde")) {
        return Err(Error::new_spanned(
            attr,
            "ShapedRecord reads no container-level `#[serde]` attribute",
        ));
    }
    let Data::Struct(data) = &input.data else {
        return Err(Error::new_spanned(
            &input.ident,
            "ShapedRecord derives only for structs",
        ));
    };
    let Fields::Named(named) = &data.fields else {
        return Err(Error::new_spanned(
            &input.ident,
            "ShapedRecord needs named fields",
        ));
    };
    let specs = named
        .named
        .iter()
        .map(FieldSpec::parse)
        .collect::<Result<Vec<_>>>()?;
    let (extra, fields) = split(&input.ident, &specs)?;

    let inits = fields.iter().map(|f| {
        let (ident, ty, key) = (f.ident, f.ty, &f.key);
        let decode = f.deserialize_with.as_ref().map_or_else(
            || quote!(<#ty as ::serde::Deserialize>::deserialize(__value)),
            |path| quote!(#path(__value)),
        );
        quote!(#ident: __shaped_field(&mut __object, #key, |__value| #decode))
    });
    let (extra_ident, extra_ty) = (extra.ident, extra.ty);
    let name = &input.ident;
    // `allow(deprecated)`: the struct literal sets every field, `#[deprecated]` ones included.
    Ok(quote! {
        #[automatically_derived]
        #[allow(deprecated)]
        impl<'de> ::serde::Deserialize<'de> for #name {
            fn deserialize<__D>(__deserializer: __D) -> ::core::result::Result<Self, __D::Error>
            where
                __D: ::serde::Deserializer<'de>,
            {
                fn __shaped_field<__T: ::core::default::Default>(
                    object: &mut ::serde_json::Map<::std::string::String, ::serde_json::Value>,
                    key: &str,
                    decode: impl ::core::ops::FnOnce(
                        &::serde_json::Value,
                    ) -> ::core::result::Result<__T, ::serde_json::Error>,
                ) -> __T {
                    let ::core::option::Option::Some(value) = object.remove(key) else {
                        return __T::default();
                    };
                    match decode(&value) {
                        ::core::result::Result::Ok(field) => field,
                        ::core::result::Result::Err(_) => {
                            object.insert(::std::borrow::ToOwned::to_owned(key), value);
                            __T::default()
                        }
                    }
                }

                let mut __object = <::serde_json::Map<::std::string::String, ::serde_json::Value> as ::serde::Deserialize>::deserialize(__deserializer)?;
                ::core::result::Result::Ok(Self {
                    #(#inits,)*
                    #extra_ident: {
                        let mut __extra = <#extra_ty as ::core::default::Default>::default();
                        ::core::iter::Extend::extend(&mut __extra, __object);
                        __extra
                    },
                })
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse_quote;

    fn specs(input: &DeriveInput) -> Vec<(String, bool, Option<String>, bool)> {
        let Data::Struct(data) = &input.data else {
            panic!("struct")
        };
        data.fields
            .iter()
            .map(|f| {
                let spec = FieldSpec::parse(f).expect("parse");
                let with = spec
                    .deserialize_with
                    .map(|p| p.to_token_stream().to_string());
                (spec.key, spec.default, with, spec.flatten)
            })
            .collect()
    }

    fn error(input: &DeriveInput) -> String {
        expand(input).expect_err("compile error").to_string()
    }

    #[test]
    fn field_attributes_set_key_default_decoder_and_flatten() {
        let input: DeriveInput = parse_quote! {
            struct Row {
                #[serde(default, skip_serializing_if = "Option::is_none")]
                r#type: Option<String>,
                #[serde(default, rename = "total", deserialize_with = "crate::de::int")]
                count: Option<i64>,
                #[serde(flatten, default)]
                extra: HashMap<String, Value>,
            }
        };
        assert_eq!(
            specs(&input),
            vec![
                ("type".into(), true, None, false),
                (
                    "total".into(),
                    true,
                    Some("crate :: de :: int".into()),
                    false
                ),
                ("extra".into(), true, None, true),
            ]
        );
        assert!(expand(&input).is_ok());
    }

    #[test]
    fn a_field_without_default_is_rejected() {
        let input: DeriveInput = parse_quote! {
            struct Row {
                name: Option<String>,
                #[serde(flatten)]
                extra: HashMap<String, Value>,
            }
        };
        assert!(error(&input).contains("takes `#[serde(default)]`"));
    }

    #[test]
    fn the_flatten_field_is_required_and_single() {
        let none: DeriveInput = parse_quote! {
            struct Row {
                #[serde(default)]
                name: Option<String>,
            }
        };
        assert!(error(&none).contains("needs a `#[serde(flatten)]` field"));
        let two: DeriveInput = parse_quote! {
            struct Row {
                #[serde(flatten)]
                a: HashMap<String, Value>,
                #[serde(flatten)]
                b: HashMap<String, Value>,
            }
        };
        assert!(error(&two).contains("takes one `#[serde(flatten)]` field"));
    }

    #[test]
    fn two_fields_reading_one_key_are_rejected() {
        let input: DeriveInput = parse_quote! {
            struct Row {
                #[serde(default)]
                total: Option<i64>,
                #[serde(default, rename = "total")]
                count: Option<i64>,
                #[serde(flatten)]
                extra: HashMap<String, Value>,
            }
        };
        assert!(error(&input).contains("two fields read the key `total`"));
    }

    #[test]
    fn unsupported_serde_attributes_are_rejected() {
        let alias: DeriveInput = parse_quote! {
            struct Row {
                #[serde(default, alias = "n")]
                name: Option<String>,
                #[serde(flatten)]
                extra: HashMap<String, Value>,
            }
        };
        assert!(error(&alias).contains("does not support `#[serde(alias)]`"));
        let default_path: DeriveInput = parse_quote! {
            struct Row {
                #[serde(default = "fallback")]
                name: Option<String>,
                #[serde(flatten)]
                extra: HashMap<String, Value>,
            }
        };
        assert!(error(&default_path).contains("bare `default`"));
        let renamed_flatten: DeriveInput = parse_quote! {
            struct Row {
                #[serde(flatten, rename = "x")]
                extra: HashMap<String, Value>,
            }
        };
        assert!(error(&renamed_flatten).contains("takes no `rename` or `deserialize_with`"));
        let container: DeriveInput = parse_quote! {
            #[serde(rename_all = "camelCase")]
            struct Row {
                #[serde(flatten)]
                extra: HashMap<String, Value>,
            }
        };
        assert!(error(&container).contains("container-level"));
    }

    #[test]
    fn only_plain_structs_derive() {
        let generic: DeriveInput = parse_quote! {
            struct Row<T> {
                #[serde(flatten)]
                extra: T,
            }
        };
        assert!(error(&generic).contains("generic"));
        let tuple: DeriveInput = parse_quote!(
            struct Row(String);
        );
        assert!(error(&tuple).contains("named fields"));
        let variant: DeriveInput = parse_quote!(
            enum Row {
                A,
            }
        );
        assert!(error(&variant).contains("only for structs"));
    }
}
