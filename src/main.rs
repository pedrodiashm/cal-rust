use chrono::{Datelike, Local, NaiveDate};
use std::env;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    let hoje = Local::now().date_naive();

    match args.len() {
        1 => print_mes(hoje.year(), hoje.month()),
        2 => {
            let ano: i32 = args[1].parse().expect("Ano inválido");
            print_ano(ano);
        }
        3 => {
            let mes: u32 = args[1].parse().expect("Mês inválido");
            let ano: i32 = args[2].parse().expect("Ano inválido");

            print_mes(ano, mes);
        }

        _ => {
            eprintln!("Uso cal [[mes] ano]");
            process::exit(1);
        }
    }
}

fn dias_no_mes(ano: i32, mes: u32) -> u32 {
    let (prox_ano, prox_mes) = if mes == 12 {
        (ano + 1, 1)
    } else {
        (ano, mes + 1)
    };
    // último dia do mês
    // sem ; no final para return (expression)
    NaiveDate::from_ymd_opt(prox_ano, prox_mes, 1)
        .unwrap()
        .pred_opt()
        .unwrap()
        .day()
}

// ponteiro str estatico, n aloca no heap e diz ao compilador
// que a refs (jan, fev) nunca expiram
fn nome_mes(mes: u32) -> &'static str {
    match mes {
        1 => "Janeiro",
        2 => "Fevereiro",
        3 => "Março",
        4 => "Abril",
        5 => "Maio",
        6 => "Junho",
        7 => "Julho",
        8 => "Agosto",
        9 => "Setembro",
        10 => "Outubro",
        11 => "Novembro",
        12 => "Dezembro",
        _ => unreachable!(),
    }
}

// fn primeiro_print_mes(ano: i32, mes: u32 ) {
//     let primeiro_dia = match NaiveDate::from_ymd_opt(ano, mes, 1) {
//         Some(d)=> d,
//         None => {
//             eprintln!("Data nao existe {mes}/{ano}");
//             process::exit(1);
//         }
//     };
//     let titulo = format!("{} {}", nome_mes(mes), ano);
//     println!("{:^22}", titulo);
//     println!("Do Se Te Qr Qn Sx Sa");
//
//     let inicio_semana = primeiro_dia.weekday().num_days_from_sunday();
//
//     for _ in 0..inicio_semana{
//         print!("   ")
//     };
//
//     let total_dias = dias_no_mes(ano, mes);
//
//     let mut coluna = inicio_semana;
//
//
//     for dia in 1..=total_dias{
//         print!("{:>2}", dia);
//         coluna += 1;
//
//         if coluna == 7 {
//             println!();
//             coluna = 0;
//         }
//     }
//     if coluna != 0 {
//             println!();
//         }
// }

fn gerar_mes(ano: i32, mes: u32, mostrar_ano: bool) -> Vec<String> {
    let primeiro_dia = match NaiveDate::from_ymd_opt(ano, mes, 1) {
        Some(d) => d,
        None => {
            eprintln!("Data nao existe {mes}/{ano}");
            process::exit(1);
        }
    };

    let mut linhas = Vec::with_capacity(8);

    let titulo = if mostrar_ano {
        format!("{} {}", nome_mes(mes), ano)
    } else {
        format!("{}", nome_mes(mes))
    };

    linhas.push(format!("{:^20}", titulo));
    linhas.push("Do Se Te Qr Qn Sx Sa".to_string());

    let inicio_semana = primeiro_dia.weekday().num_days_from_sunday();
    let total_dias = dias_no_mes(ano, mes);

    let mut coluna = inicio_semana;

    let mut linha_atual = String::new();

    for _ in 0..inicio_semana {
        linha_atual.push_str("   ");
    }

    for dia in 1..=total_dias {
        if coluna == 6 {
            linha_atual.push_str(&format!("{:>2}", dia));
            linhas.push(linha_atual);
            linha_atual = String::new();
            coluna = 0
        } else {
            linha_atual.push_str(&format!("{:>2} ", dia));
            coluna += 1;
        }
    }

    if coluna != 0 {
        linhas.push(format!("{:<20}", linha_atual));
    }

    while linhas.len() < 8 {
        linhas.push(" ".repeat(20));
    }
    linhas
}

fn print_ano(ano: i32) {
    println!("{:^66} ", ano);

    let meses: Vec<Vec<String>> = (1..=12).map(|m| gerar_mes(ano, m, false)).collect();

    for tri in meses.chunks(3) {
        for linha in 0..8 {
            println!("{}   {}   {}", tri[0][linha], tri[1][linha], tri[2][linha]);
        }
        println!();
    }
}

fn print_mes(ano: i32, mes: u32) {
    for linha in gerar_mes(ano, mes, true) {
        println!("{}", linha);
    }
}
