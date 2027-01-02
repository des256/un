use proc_macro::{Delimiter, Group, TokenStream, TokenTree};

#[proc_macro_attribute]
pub fn region(attr: TokenStream, item: TokenStream) -> TokenStream {
    match region_impl(attr, item) {
        Ok(ts) => ts,
        Err(e) => compile_error_ts(&e),
    }
}

#[proc_macro_derive(Element)]
pub fn derive_element(item: TokenStream) -> TokenStream {
    match derive_element_impl(item) {
        Ok(ts) => ts,
        Err(e) => compile_error_ts(&e),
    }
}

fn compile_error_ts(msg: &str) -> TokenStream {
    format!("compile_error!({:?});", msg).parse().unwrap()
}

// ─── Token stream helpers ─────────────────────────────────────────────────────

struct Ts(Vec<TokenTree>, usize);

impl Ts {
    fn new(s: TokenStream) -> Self {
        Ts(s.into_iter().collect(), 0)
    }
    fn peek(&self) -> Option<&TokenTree> {
        self.0.get(self.1)
    }
    fn next(&mut self) -> Option<TokenTree> {
        let t = self.0.get(self.1).cloned();
        if t.is_some() {
            self.1 += 1;
        }
        t
    }
    fn is_kw(&self, s: &str) -> bool {
        matches!(self.peek(), Some(TokenTree::Ident(i)) if i.to_string() == s)
    }
    fn is_punct(&self, c: char) -> bool {
        matches!(self.peek(), Some(TokenTree::Punct(p)) if p.as_char() == c)
    }
    fn is_group(&self, d: Delimiter) -> bool {
        matches!(self.peek(), Some(TokenTree::Group(g)) if g.delimiter() == d)
    }
    fn ident(&mut self) -> Result<String, String> {
        match self.next() {
            Some(TokenTree::Ident(i)) => Ok(i.to_string()),
            Some(t) => Err(format!("expected identifier, got `{t}`")),
            None => Err("expected identifier, got end of input".into()),
        }
    }
    fn expect_kw(&mut self, s: &str) -> Result<(), String> {
        match self.next() {
            Some(TokenTree::Ident(i)) if i.to_string() == s => Ok(()),
            Some(t) => Err(format!("expected `{s}`, got `{t}`")),
            None => Err(format!("expected `{s}`, got end of input")),
        }
    }
    fn expect_punct(&mut self, c: char) -> Result<(), String> {
        match self.next() {
            Some(TokenTree::Punct(p)) if p.as_char() == c => Ok(()),
            Some(t) => Err(format!("expected `{c}`, got `{t}`")),
            None => Err(format!("expected `{c}`, got end of input")),
        }
    }
    fn take_group(&mut self, d: Delimiter) -> Result<Group, String> {
        match self.next() {
            Some(TokenTree::Group(g)) if g.delimiter() == d => Ok(g),
            Some(t) => Err(format!("expected group, got `{t}`")),
            None => Err("expected group, got end of input".into()),
        }
    }
}

fn skip_outer_attrs(ts: &mut Ts) {
    while ts.is_punct('#') {
        ts.next();
        if ts.is_group(Delimiter::Bracket) {
            ts.next();
        }
    }
}

fn skip_visibility(ts: &mut Ts) {
    if ts.is_kw("pub") {
        ts.next();
        if ts.is_group(Delimiter::Parenthesis) {
            ts.next();
        }
    }
}

// Collect type tokens; stops at ',' or '>' at angle-bracket depth 0.
fn collect_type(ts: &mut Ts) -> TokenStream {
    let mut out = Vec::new();
    let mut depth: i32 = 0;
    loop {
        match ts.peek() {
            None => break,
            Some(TokenTree::Punct(p)) => {
                let c = p.as_char();
                if c == ',' && depth == 0 {
                    break;
                }
                if c == '<' {
                    depth += 1;
                } else if c == '>' {
                    if depth > 0 {
                        depth -= 1;
                    } else {
                        break;
                    }
                }
                out.push(ts.next().unwrap());
            }
            Some(_) => out.push(ts.next().unwrap()),
        }
    }
    out.into_iter().collect()
}

// ─── #[derive(Element)] ───────────────────────────────────────────────────────

fn derive_element_impl(item: TokenStream) -> Result<TokenStream, String> {
    let mut ts = Ts::new(item);
    skip_outer_attrs(&mut ts);
    skip_visibility(&mut ts);

    if !ts.is_kw("struct") {
        let what = ts
            .peek()
            .map_or_else(|| "end of input".to_string(), |t| format!("`{t}`"));
        return Err(format!(
            "#[derive(Element)] can only be applied to a struct, found {what}"
        ));
    }
    ts.expect_kw("struct")?;
    let name = ts.ident()?;

    // Skip optional generic parameters <...>
    if ts.is_punct('<') {
        let mut depth: i32 = 0;
        loop {
            match ts.peek() {
                None => break,
                Some(TokenTree::Punct(p)) => {
                    let c = p.as_char();
                    ts.next();
                    if c == '<' {
                        depth += 1;
                    } else if c == '>' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                }
                _ => {
                    ts.next();
                }
            }
        }
    }

    // Skip optional where clause
    if ts.is_kw("where") {
        ts.next();
        loop {
            match ts.peek() {
                None => break,
                Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => break,
                Some(TokenTree::Punct(p)) if p.as_char() == ';' => break,
                _ => {
                    ts.next();
                }
            }
        }
    }

    match ts.peek() {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => {}
        Some(TokenTree::Punct(p)) if p.as_char() == ';' => {
            return Err(format!(
                "#[derive(Element)] requires a struct with named fields; \
                 `{name}` is a unit struct"
            ));
        }
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => {
            return Err(format!(
                "#[derive(Element)] requires a struct with named fields; \
                 `{name}` is a tuple struct"
            ));
        }
        Some(t) => {
            return Err(format!(
                "#[derive(Element)]: unexpected token `{t}` after struct `{name}`"
            ));
        }
        None => {
            return Err(format!(
                "#[derive(Element)]: expected struct body after `{name}`"
            ));
        }
    }

    let body = ts.take_group(Delimiter::Brace)?;
    let fields = parse_struct_fields(body.stream())?;
    Ok(gen_element_impl(&name, &fields))
}

fn parse_struct_fields(stream: TokenStream) -> Result<Vec<(String, TokenStream)>, String> {
    let mut ts = Ts::new(stream);
    let mut fields = Vec::new();
    while ts.peek().is_some() {
        skip_outer_attrs(&mut ts);
        skip_visibility(&mut ts);
        if ts.peek().is_none() {
            break;
        }
        let fname = ts.ident()?;
        ts.expect_punct(':')?;
        let ftype = collect_type(&mut ts);
        if ftype.is_empty() {
            return Err(format!("field `{fname}` has no type"));
        }
        fields.push((fname, ftype));
        if ts.is_punct(',') {
            ts.next();
        }
    }
    Ok(fields)
}

fn gen_element_impl(struct_name: &str, fields: &[(String, TokenStream)]) -> TokenStream {
    let n = fields.len();

    // Helpers: const fns for layout size (mirrors Layout::size and ScalarKind::size).
    // These are const fn because Layout::size is not const fn, but we need const context
    // for static initializers (Field offsets, struct size).
    let helpers: TokenStream = r#"
        const fn __scalar_kind_size(k: &::compute::ScalarKind) -> usize {
            match k {
                ::compute::ScalarKind::Bool
                | ::compute::ScalarKind::U8
                | ::compute::ScalarKind::I8 => 1,
                ::compute::ScalarKind::U16 | ::compute::ScalarKind::I16 => 2,
                ::compute::ScalarKind::U32
                | ::compute::ScalarKind::I32
                | ::compute::ScalarKind::F32 => 4,
                ::compute::ScalarKind::U64
                | ::compute::ScalarKind::I64
                | ::compute::ScalarKind::F64 => 8,
            }
        }
        const fn __layout_size(l: &::compute::Layout) -> usize {
            match l {
                ::compute::Layout::Scalar(k) => __scalar_kind_size(k),
                ::compute::Layout::Vector(k, n) => __scalar_kind_size(k) * *n,
                ::compute::Layout::Matrix(k, n) => __scalar_kind_size(k) * *n * *n,
                ::compute::Layout::Quaternion(k) => __scalar_kind_size(k) * 4,
                ::compute::Layout::Complex(k) => __scalar_kind_size(k) * 2,
                ::compute::Layout::Struct { size, .. } => *size,
            }
        }
    "#
    .parse()
    .unwrap();

    let mut inner = helpers;

    // static __L{i}: ::compute::Layout = <FieldType as ::compute::Element>::LAYOUT;
    for (i, (_, ftype)) in fields.iter().enumerate() {
        let head: TokenStream = format!("static __L{i}: ::compute::Layout = <")
            .parse()
            .unwrap();
        let tail: TokenStream = " as ::compute::Element>::LAYOUT;".parse().unwrap();
        let mut stmt = head;
        stmt.extend(ftype.clone());
        stmt.extend(tail);
        inner.extend(stmt);
    }

    // static __FIELDS: [::compute::Field; N] = [...];
    {
        let header: TokenStream = format!("static __FIELDS: [::compute::Field; {n}] =")
            .parse()
            .unwrap();
        inner.extend(header);

        let mut arr_inner = TokenStream::new();
        for (i, (fname, _)) in fields.iter().enumerate() {
            if i > 0 {
                let comma: TokenStream = ",".parse().unwrap();
                arr_inner.extend(comma);
            }
            let offset_expr = if i == 0 {
                "0".to_string()
            } else {
                (0..i)
                    .map(|j| format!("__layout_size(&__L{j})"))
                    .collect::<Vec<_>>()
                    .join(" + ")
            };
            let entry: TokenStream = format!(
                "::compute::Field {{ name: {fname_lit}, offset: {offset_expr}, layout: &__L{i} }}",
                fname_lit = format!("{fname:?}"),
            )
            .parse()
            .unwrap();
            arr_inner.extend(entry);
        }

        let arr_group = TokenTree::Group(Group::new(Delimiter::Bracket, arr_inner));
        inner.extend(std::iter::once(arr_group));
        let semi: TokenStream = ";".parse().unwrap();
        inner.extend(semi);
    }

    // impl ::compute::Element for StructName { ... }
    {
        let impl_head: TokenStream = format!("impl ::compute::Element for {struct_name}")
            .parse()
            .unwrap();
        inner.extend(impl_head);

        let mut impl_inner = TokenStream::new();

        // const LAYOUT: ::compute::Layout = ::compute::Layout::Struct { ... };
        {
            let size_expr = if n == 0 {
                "0".to_string()
            } else {
                (0..n)
                    .map(|i| format!("__layout_size(&__L{i})"))
                    .collect::<Vec<_>>()
                    .join(" + ")
            };
            let layout_val: TokenStream = format!(
                "const LAYOUT: ::compute::Layout = ::compute::Layout::Struct {{ \
                     name: {name_lit}, size: {size_expr}, fields: &__FIELDS }};",
                name_lit = format!("{struct_name:?}"),
            )
            .parse()
            .unwrap();
            impl_inner.extend(layout_val);
        }

        // fn write(self, bytes: &mut [u8]) { ... }
        {
            let fn_head: TokenStream = "fn write(self, bytes: &mut [u8])".parse().unwrap();
            impl_inner.extend(fn_head);

            let mut write_body = TokenStream::new();
            let init: TokenStream = "let mut __offset = 0usize;".parse().unwrap();
            write_body.extend(init);

            for (fname, ftype) in fields.iter() {
                // { let __size = <FType as ::compute::Element>::LAYOUT.size();
                //   <FType as ::compute::Element>::write(self.fname,
                //       &mut bytes[__offset..__offset + __size]);
                //   __offset += __size; }
                let head: TokenStream = "{ let __size = <".parse().unwrap();
                let mid1: TokenStream =
                    " as ::compute::Element>::LAYOUT.size(); <".parse().unwrap();
                let mid2: TokenStream = format!(
                    " as ::compute::Element>::write(self.{fname}, \
                     &mut bytes[__offset..__offset + __size]); \
                     __offset += __size; }}"
                )
                .parse()
                .unwrap();

                let mut stmt = head;
                stmt.extend(ftype.clone());
                stmt.extend(mid1);
                stmt.extend(ftype.clone());
                stmt.extend(mid2);
                write_body.extend(stmt);
            }

            let fin: TokenStream = "let _ = __offset;".parse().unwrap();
            write_body.extend(fin);
            let wbg = TokenTree::Group(Group::new(Delimiter::Brace, write_body));
            impl_inner.extend(std::iter::once(wbg));
        }

        // fn read(bytes: &[u8]) -> Self { ... }
        {
            let fn_head: TokenStream = "fn read(bytes: &[u8]) -> Self".parse().unwrap();
            impl_inner.extend(fn_head);

            let mut read_body = TokenStream::new();
            let init: TokenStream = "let mut __offset = 0usize;".parse().unwrap();
            read_body.extend(init);

            for (fname, ftype) in fields.iter() {
                // let fname = { let __size = <FType as ...>::LAYOUT.size();
                //   let __v = <FType as ...>::read(&bytes[__offset..__offset + __size]);
                //   __offset += __size; __v };
                let head: TokenStream = format!("let {fname} = {{ let __size = <").parse().unwrap();
                let mid1: TokenStream = " as ::compute::Element>::LAYOUT.size(); let __v = <"
                    .parse()
                    .unwrap();
                let mid2: TokenStream = " as ::compute::Element>::read(\
                     &bytes[__offset..__offset + __size]); \
                     __offset += __size; __v };"
                    .parse()
                    .unwrap();

                let mut stmt = head;
                stmt.extend(ftype.clone());
                stmt.extend(mid1);
                stmt.extend(ftype.clone());
                stmt.extend(mid2);
                read_body.extend(stmt);
            }

            let fin: TokenStream = "let _ = __offset;".parse().unwrap();
            read_body.extend(fin);

            // Self { field0, field1, ... }
            let self_head: TokenStream = "Self {".parse().unwrap();
            read_body.extend(self_head);
            for (fname, _) in fields.iter() {
                let fi: TokenStream = format!("{fname},").parse().unwrap();
                read_body.extend(fi);
            }
            let self_close: TokenStream = "}".parse().unwrap();
            read_body.extend(self_close);

            let rbg = TokenTree::Group(Group::new(Delimiter::Brace, read_body));
            impl_inner.extend(std::iter::once(rbg));
        }

        let impl_group = TokenTree::Group(Group::new(Delimiter::Brace, impl_inner));
        inner.extend(std::iter::once(impl_group));
    }

    // Wrap everything in `const _: () = { ... };`
    let mut output = TokenStream::new();
    let outer_head: TokenStream = "const _: () =".parse().unwrap();
    output.extend(outer_head);
    output.extend(std::iter::once(TokenTree::Group(Group::new(
        Delimiter::Brace,
        inner,
    ))));
    let semi: TokenStream = ";".parse().unwrap();
    output.extend(semi);
    output
}

// ─── #[region] ────────────────────────────────────────────────────────────────

fn region_impl(attr: TokenStream, item: TokenStream) -> Result<TokenStream, String> {
    let licence_expr = parse_licence(attr)?;

    let tokens: Vec<TokenTree> = item.into_iter().collect();

    // Find `fn` keyword
    let fn_pos = tokens
        .iter()
        .position(|t| matches!(t, TokenTree::Ident(i) if i.to_string() == "fn"))
        .ok_or("`#[region]` can only be applied to a function")?;

    // Function name follows `fn`
    let fn_name = match tokens.get(fn_pos + 1) {
        Some(TokenTree::Ident(i)) => i.to_string(),
        Some(t) => return Err(format!("`#[region]` expected function name, got `{t}`")),
        None => return Err("`#[region]` expected function name after `fn`".to_string()),
    };

    // Find the first `(...)` group after fn + name: the parameter list
    let params_pos = tokens[fn_pos + 2..]
        .iter()
        .position(|t| matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Parenthesis))
        .map(|p| fn_pos + 2 + p)
        .ok_or("`#[region]` function has no parameter list")?;

    let params_group = match &tokens[params_pos] {
        TokenTree::Group(g) => g.clone(),
        _ => unreachable!(),
    };

    let first_param = extract_first_param(params_group.stream())?;

    // The body is the last top-level `{...}` group
    let body_pos = tokens
        .iter()
        .rposition(|t| matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace))
        .ok_or("`#[region]` function has no body")?;

    let body = match &tokens[body_pos] {
        TokenTree::Group(g) => g.clone(),
        _ => unreachable!(),
    };

    // New body: { first_param.graph().region("fn_name", licence, || { original }) }
    let call_head: TokenStream = format!(
        "{first_param}.graph().region({fn_name_lit}, {licence_expr}, ||",
        fn_name_lit = format!("{fn_name:?}"),
    )
    .parse()
    .unwrap();

    let mut call_inner = TokenStream::new();
    call_inner.extend(call_head);
    call_inner.extend(std::iter::once(TokenTree::Group(body)));
    let call_close: TokenStream = ")".parse().unwrap();
    call_inner.extend(call_close);

    let new_body = TokenTree::Group(Group::new(Delimiter::Brace, call_inner));

    let mut output: TokenStream = tokens[..body_pos].iter().cloned().collect();
    output.extend(std::iter::once(new_body));
    Ok(output)
}

fn extract_first_param(stream: TokenStream) -> Result<String, String> {
    let mut ts = Ts::new(stream);
    if ts.peek().is_none() {
        return Err("`#[region]` function must have at least one parameter".to_string());
    }
    // Skip leading `mut`
    if ts.is_kw("mut") {
        ts.next();
    }
    ts.ident()
        .map_err(|_| "`#[region]` first parameter must be a simple identifier pattern".to_string())
}

fn parse_licence(attr: TokenStream) -> Result<String, String> {
    let tokens: Vec<TokenTree> = attr.into_iter().collect();
    match tokens.as_slice() {
        [] => Ok("::compute::ir::Licence::Exact".to_string()),
        [TokenTree::Ident(id)] => match id.to_string().as_str() {
            "exact" => Ok("::compute::ir::Licence::Exact".to_string()),
            "reorderable" => Ok("::compute::ir::Licence::Reorderable".to_string()),
            other => Err(format!("`#[region]`: unknown licence `{other}`")),
        },
        [TokenTree::Ident(id), TokenTree::Group(g)]
            if id.to_string() == "quant" && g.delimiter() == Delimiter::Parenthesis =>
        {
            let inner: Vec<TokenTree> = g.stream().into_iter().collect();
            match inner.as_slice() {
                [
                    TokenTree::Ident(ki),
                    TokenTree::Punct(eq),
                    TokenTree::Literal(lit),
                ] if ki.to_string() == "calib" && eq.as_char() == '=' => {
                    let s = lit.to_string();
                    Ok(format!(
                        "::compute::ir::Licence::Quant {{ calibration: ::std::string::String::from({s}) }}"
                    ))
                }
                _ => Err("`#[region]`: `quant` requires `calib = \"...\"` argument".to_string()),
            }
        }
        _ => Err(format!(
            "`#[region]`: unrecognized licence argument `{}`",
            tokens
                .iter()
                .map(|t| t.to_string())
                .collect::<Vec<_>>()
                .join("")
        )),
    }
}
