# cal-rust

Implementação em Rust do utilitário de linha de comando Unix `cal`, desenvolvida para exibir calendários mensais e anuais diretamente no terminal em português.

## Funcionalidades

- **Mês atual:** Exibe o calendário do mês corrente quando executado sem argumentos.
- **Ano completo:** Exibe todos os 12 meses organizados em uma grade 3x4 (trimestres lado a lado) ao informar apenas o ano.
- **Mês específico:** Exibe o calendário de um mês e ano determinados.
- **Localização em PT-BR:** Nomes dos meses e cabeçalho dos dias da semana (`Do Se Te Qr Qn Sx Sa`) em português.
- **Validação de datas:** Verificação de meses inexistentes e cálculo automático de anos bissextos via `chrono`.

## Pré-requisitos

- [Rust e Cargo](https://www.rust-lang.org/tools/install) instalados.

## Instalação e Compilação

Clone o repositório e compile o projeto em modo release:

```bash
git clone [https://github.com/pedrodiashm/cal-rust.git](https://github.com/pedrodiashm/cal-rust.git)
cd cal-rust
cargo build --release
