fn main(){
  let php = easy_frontend_core::brace::Syntax{ decl_keywords:&["$", "let", "var"], func_keyword:"function", class_keyword:"class", semicolon_optional:true, print_builtin:"echo", types:easy_frontend_core::TypeStrategy::Dynamic, generics:easy_frontend_core::GenericsStrategy::DynamicMap, memory:easy_frontend_core::MemoryModel::Dynamic, implicit_return:false };
  match easy_frontend_core::brace::parse("function main() { $a = \"ab\"; $b = \"cd\"; echo $a . $b; }",&php){Ok(a)=>println!("parse OK, body={:#?}", a.funcs[0].body),Err(e)=>println!("ERR {e}")}
}
