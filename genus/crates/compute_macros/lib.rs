use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn kernel(attr: TokenStream, item: TokenStream) -> TokenStream {
    todo!()
}

#[proc_macro_attribute]
pub fn region(attr: TokenStream, item: TokenStream) -> TokenStream {
    todo!()
}

#[proc_macro_derive(Element)]
pub fn derive_element(item: TokenStream) -> TokenStream {
    todo!()
}
