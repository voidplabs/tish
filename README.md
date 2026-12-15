# tish

A shell built incrementally in stages with strictly defined scopes.

## Roadmap

1. **Bare Minimum** — A minimal working shell supporting trivial single commands.
2. **Fundamentals** — Support for arguments, changing the active directory, input/output redirection, and pipes.
3. **Intermediate** — *(To be defined)*

---

## 1. Bare Minimum

In this stage, we implemented a minimal single-file shell interpreter capable of executing basic single commands (e.g., `ls`).

---

## 2. Fundamentals

In this stage, the scope expands to include a dedicated **lexer**, **parser**, and **AST** to handle more complex shell syntax.

### Supported Commands (Examples)

```sh
print "hello"
ls
cat a.txt
cd folder
cat a.txt > b.md
sort < names.txt
ls -l | grep 'a'
```

### Grammar

The shell syntax for this stage is defined using Extended Backus–Naur Form (EBNF):

```ebnf
line        = pipeline? ;
pipeline    = command ( "|" command )* ;
command     = item+ ;
item        = WORD | redirection ;
redirection = ( "<" | ">" | ">>" ) WORD ;
```

### Design & Architecture

Before implementation, we will design and plan the core components:

#### Lexer

*Responsibilities: Tokenizing raw input into a stream of tokens (e.g., `WORD`, `PIPE`, `REDIRECT_IN`, `REDIRECT_OUT`, `REDIRECT_APPEND`), handling quotes and whitespace.*

#### Parser

*Responsibilities: Consuming the token stream according to the EBNF grammar and constructing the AST, while reporting syntax errors.*

#### AST

*Responsibilities: Defining the node structures representing pipelines, commands, arguments, and redirections for execution.*
