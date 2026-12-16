use shrincs_api::js;
fn main() {
    let j = js::parse(&std::fs::read_to_string("/srv/shrincs-port/diff-a/folded.json").unwrap()).unwrap();
    let texts: Vec<&str> = j["texts"].as_array().unwrap().iter().map(|t| t.as_str().unwrap()).collect();
    for r in j["res"].as_array().unwrap() {
        let source = r["source"].as_str().unwrap().replace("shrincs(?!net)", "shrincs(?:$|[^n]|n(?:$|[^e]|e(?:$|[^t])))");
        let re = js::Folded::new(&source);
        let want: Vec<usize> = r["hits"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect();
        let got: Vec<usize> = (0..texts.len()).filter(|i| re.is_match(texts[*i])).collect();
        let first = want.iter().zip(&got).find(|(a, b)| a != b).map(|(a, b)| texts[*a.min(b)]);
        let strips = r["strips"].as_array().unwrap().iter().filter(|s| re.blank(texts[s[0].as_u64().unwrap() as usize]) != s[1].as_str().unwrap()).count();
        println!("{} {} hits, {} strips, {strips} differ: {}", if want == got { "equal" } else { "DIFFERENT" }, want.len(), r["strips"].as_array().unwrap().len(), source.chars().take(60).collect::<String>());
        if let Some(f) = first { println!("   {f:?}"); }
    }
}
