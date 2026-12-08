use quote::{format_ident, quote};
use syn::{
    Data, DeriveInput, Error, Field, Fields, Index, Lifetime, Type, parse_quote,
    visit_mut::{self, VisitMut},
};

use crate::ecs_path;

struct ToStatic;
impl VisitMut for ToStatic {
    fn visit_lifetime_mut(&mut self, lt: &mut Lifetime) {
        *lt = Lifetime::new("'static", lt.ident.span());
    }
}

struct Replace<'a> {
    from: &'a Lifetime,
    to: Lifetime,
}
impl VisitMut for Replace<'_> {
    fn visit_lifetime_mut(&mut self, lt: &mut Lifetime) {
        if lt.ident == self.from.ident {
            *lt = self.to.clone();
        }
        visit_mut::visit_lifetime_mut(self, lt);
    }
}

/// True if the field has `#[system_param(ignore)]`.
fn is_ignored(field: &Field) -> syn::Result<bool> {
    let mut ignore = false;
    for attr in &field.attrs {
        if attr.path().is_ident("system_param") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("ignore") {
                    ignore = true;
                    Ok(())
                } else {
                    Err(meta.error("unknown system_param attribute, expected `ignore`"))
                }
            })?;
        }
    }
    Ok(ignore)
}

pub(super) fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let ecs = ecs_path();
    let name = &input.ident;

    let fields = match &input.data {
        Data::Struct(s) => &s.fields,
        _ => {
            return Err(Error::new_spanned(
                name,
                "SystemParam can only be derived for structs",
            ));
        }
    };

    let world_lt = input
        .generics
        .lifetimes()
        .next()
        .ok_or_else(|| {
            Error::new_spanned(
                &input.generics,
                "struct needs a lifetime parameter, e.g. `MyParam<'w>`",
            )
        })?
        .lifetime
        .clone();

    let mut ignored: Vec<bool> = Vec::new();
    let mut tys: Vec<&Type> = Vec::new();
    for f in fields.iter() {
        let ig = is_ignored(f)?;
        ignored.push(ig);
        if !ig {
            tys.push(&f.ty);
        }
    }

    let static_tys: Vec<Type> = tys
        .iter()
        .map(|t| {
            let mut t = (*t).clone();
            ToStatic.visit_type_mut(&mut t);
            t
        })
        .collect();

    let n = tys.len();
    let idx: Vec<Index> = (0..n).map(Index::from).collect();
    let states: Vec<_> = (0..n).map(|i| format_ident!("__s{i}")).collect();
    let params: Vec<_> = (0..n).map(|i| format_ident!("__p{i}")).collect();

    let mut next = 0;
    let values: Vec<proc_macro2::TokenStream> = ignored
        .iter()
        .map(|&ig| {
            if ig {
                quote!(::core::default::Default::default())
            } else {
                let p = &params[next];
                next += 1;
                quote!(#p)
            }
        })
        .collect();

    let construct = match fields {
        Fields::Named(f) => {
            let names = f.named.iter().map(|f| f.ident.as_ref().unwrap());
            quote! { #name { #(#names: #values),* } }
        }
        Fields::Unnamed(_) => quote! { #name ( #(#values),* ) },
        Fields::Unit => quote! { #name },
    };

    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let mut item_ty: Type = parse_quote!(#name #ty_generics);
    Replace {
        from: &world_lt,
        to: Lifetime::new("'__w", proc_macro2::Span::call_site()),
    }
    .visit_type_mut(&mut item_ty);

    let sp = quote!(#ecs::system::system_param::SystemParam);
    let world = quote!(#ecs::world::World);
    let meta = quote!(#ecs::system::meta::SystemMeta);
    let access = quote!(#ecs::system::access::Access);
    let access_err = quote!(#ecs::system::access::AccessError);
    let uwc = quote!(#ecs::world::unsafe_world_cell::UnsafeWorldCell);
    let tick = quote!(#ecs::world::change_detection::Tick);

    Ok(quote! {
        impl #impl_generics #sp for #name #ty_generics #where_clause {
            type State = ( #( <#static_tys as #sp>::State, )* );
            type Item<'__w> = #item_ty;

            fn init_state(
                world: &mut #world,
                meta: &mut #meta,
            ) -> Self::State {
                ( #( <#static_tys as #sp>::init_state(world, meta), )* )
            }

            fn access(
                state: &Self::State,
                access: &mut #access,
            ) -> ::core::result::Result<(), #access_err> {
                #( <#static_tys as #sp>::access(&state.#idx, access)?; )*
                ::core::result::Result::Ok(())
            }

            unsafe fn get_param<'__w>(
                state: &'__w mut Self::State,
                meta: &#meta,
                world: #uwc<'__w>,
                this_run: #tick,
            ) -> Self::Item<'__w> {
                let ( #( #states, )* ) = state;
                #(
                    let #params = unsafe {
                        <#tys as #sp>::get_param(#states, meta, world, this_run)
                    };
                )*
                #construct
            }

            fn apply(state: &mut Self::State, world: &mut #world) {
                #( <#static_tys as #sp>::apply(&mut state.#idx, world); )*
            }
        }
    })
}
