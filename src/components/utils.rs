/// Utilitários compartilhados entre os componentes CLT e PJ.

/// Converte o valor mascarado "R$ 1.234,56" em f64.
pub fn parse_currency(value: &str) -> f64 {
    value
        .replace("R$ ", "")
        .replace('.', "")
        .replace(',', ".")
        .trim()
        .parse()
        .unwrap_or(0.0)
}

/// Formata um f64 como moeda brasileira "R$ 1.234,56".
pub fn format_currency(value: f64) -> String {
    let int_value = (value * 100.0).round() as i64;
    let negative = int_value < 0;
    let abs = int_value.abs();
    let formatted = format!("{}.{:02}", abs / 100, abs % 100);
    let formatted = formatted.replace('.', ",");
    if negative {
        format!("R$ -{}", formatted)
    } else {
        format!("R$ {}", formatted)
    }
}

/// Máscara de entrada: converte dígitos digitados em "R$ 1.234,56".
pub fn mask_currency(value: &str) -> String {
    let numeric_value: String = value.chars().filter(|c| c.is_digit(10)).collect();
    let numeric_value = if numeric_value.is_empty() {
        "000".to_string()
    } else {
        format!("{:0>3}", numeric_value)
    };

    let numero: f64 = numeric_value.parse::<f64>().unwrap() / 100.0;
    let formatted_value = format!("{:.2}", numero).replace(".", ",");
    format!("R$ {}", formatted_value)
}
