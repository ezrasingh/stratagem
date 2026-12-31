extern crate proc_macro;

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput};

#[proc_macro_derive(Commander)]
pub fn command_executor_derive(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    impl_command_executor(&ast)
}

fn impl_command_executor(ast: &DeriveInput) -> TokenStream {
    let name = &ast.ident;
    let (impl_generics, ty_generics, where_clause) = ast.generics.split_for_impl();

    let gen = quote! {
        impl #impl_generics Commander for #name #ty_generics #where_clause {
            fn execute(&mut self, mut cmd: impl Command<Self> + 'static) {
                cmd.execute(self);
            }

            fn try_execute<C>(
                &mut self,
                mut cmd: C,
            ) -> Result<C::Output, C::ExecuteError>
            where
                C: TryCommand<Self> + 'static,
            {
                cmd.try_execute(self)
            }
        }
    };

    gen.into()
}
