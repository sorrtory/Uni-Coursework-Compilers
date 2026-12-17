use super::{ast::Statement, semantic::CheckedProgram};
use std::collections::BTreeMap;
use std::fmt;

pub(crate) struct Layout<'a>(pub Vec<FunctionLayout<'a>>);

pub(crate) struct FunctionLayout<'a> {
    pub name: &'a str,
    // Ключ совпадает со смещением объявления из семантической аннотации.
    pub cells: BTreeMap<usize, Cell<'a>>,
}

pub(crate) struct Cell<'a> {
    pub name: &'a str,
    pub index: usize,
}

pub(crate) fn layout<'a>(checked: &CheckedProgram<'a>) -> Result<Layout<'a>, String> {
    let mut functions = Vec::new();
    for function in &checked.ast.functions {
        let parameters = function.parameters.iter().map(|p| p.name);
        let locals = function
            .body
            .iter()
            .filter_map(|statement| match statement {
                Statement::Declare(name, _) => Some(*name),
                _ => None,
            });
        let mut cells = BTreeMap::new();
        for (index, name) in parameters.chain(locals).enumerate() {
            cells.insert(
                name.start.offset,
                Cell {
                    name: name.text,
                    index,
                },
            );
        }
        functions.push(FunctionLayout {
            name: function.name.text,
            cells,
        });
    }
    Ok(Layout(functions))
}

impl fmt::Display for Layout<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, function) in self.0.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "Function {}", function.name)?;
            for cell in function.cells.values() {
                write!(f, "\n  {} -> {}", cell.name, cell.index)?;
            }
        }
        Ok(())
    }
}

#[test]
fn resolves_cells_by_declaration_instead_of_name_order() {
    use super::{ast::build, lexer::lex, parser::parse, semantic::check};

    let source = "package main
func f(z chan int, a chan int) { n := <-a; z <- n }
func main() {}";
    let tree = parse(lex(source).unwrap()).unwrap();
    let checked = check(build(tree).unwrap()).unwrap();
    let layout = layout(&checked).unwrap();
    let cells = &layout.0[0].cells;
    let indices: Vec<_> = checked
        .annotations
        .values()
        .filter_map(|entry| entry.declaration)
        .map(|decl| cells[&decl.start.offset].index)
        .collect();
    assert_eq!(indices, [1, 0, 2]);
    assert!(layout.0[1].cells.is_empty());
}
