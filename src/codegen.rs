use crate::parser::{Program, Statement};

/// Emits GNU assembler syntax for Linux x86-64 using the System V ABI.
/// The compiler owns instruction selection and assembly generation; `cc`
/// is currently used only for assembling/linking the emitted file.
pub fn emit_x86_64_linux(program: &Program) -> String {
    let mut output = String::from(
        ".section .rodata\n"
    );

    for (index, statement) in program.statements.iter().enumerate() {
        if let Statement::Print(text) = statement {
            output.push_str(&format!(".Lslov_str_{index}:\n"));
            output.push_str("  .byte ");
            for byte in text.as_bytes() {
                output.push_str(&format!("{byte}, "));
            }
            output.push_str("0\n");
        }
    }

    output.push_str(
        "\n.section .text\n\
         .globl main\n\
         .type main, @function\n\
         main:\n\
         push %rbp\n\
         mov %rsp, %rbp\n"
    );

    for (index, statement) in program.statements.iter().enumerate() {
        if let Statement::Print(_) = statement {
            output.push_str(&format!(
                "  lea .Lslov_str_{index}(%rip), %rdi\n\
                 call puts@PLT\n"
            ));
        }
    }

    output.push_str(
        "  xor %eax, %eax\n\
         pop %rbp\n\
         ret\n\
         .size main, .-main\n\
         .section .note.GNU-stack,\"\",@progbits\n"
    );
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lexer::lex, parser::parse};

    #[test]
    fn emits_native_assembly() {
        let program = parse(lex("main { print(\"hello\") }").unwrap()).unwrap();
        let asm = emit_x86_64_linux(&program);
        assert!(asm.contains("call puts@PLT"));
        assert!(asm.contains(".Lslov_str_0"));
    }
}
