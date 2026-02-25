use axum::Router;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use std::env;
use std::fmt::Display;
use std::net::SocketAddr;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Length,
    Mass,
    Data,
    Time,
    Temp,
}

#[derive(Clone, Copy)]
enum Temp {
    C,
    F,
    K,
}

#[derive(Clone, Copy)]
enum Unit {
    Length(f64),
    Mass(f64),
    Data(f64),
    Time(f64),
    Temp(Temp),
}

#[derive(Clone, Copy)]
struct Item {
    unit: Unit,
    kind: Kind,
}

#[derive(Clone)]
struct App;

impl Display for Temp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Temp::C => write!(f, "c"),
            Temp::F => write!(f, "f"),
            Temp::K => write!(f, "k"),
        }
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("usage: unit <value> <from> <to>");
        println!("usage: unit serve <port>");
        println!("usage: unit list");
        return;
    }
    if args[0] == "list" {
        println!("length: mm cm m km in ft yd mi");
        println!("mass: mg g kg oz lb");
        println!("data: b kb mb gb kib mib gib");
        println!("time: ms s min h d");
        println!("temp: c f k");
        return;
    }
    if args[0] == "serve" {
        let port = if args.len() > 1 {
            args[1].parse::<u16>().unwrap_or(4174)
        } else {
            4174
        };
        if let Err(err) = serve(port).await {
            eprintln!("{err}");
        }
        return;
    }
    if args.len() != 3 {
        eprintln!("invalid args");
        std::process::exit(1);
    }
    let value = match args[0].parse::<f64>() {
        Ok(value) => value,
        Err(_) => {
            eprintln!("invalid value");
            std::process::exit(1);
        }
    };
    match run(value, &args[1], &args[2]) {
        Ok(text) => println!("{text}"),
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(1);
        }
    }
}

fn run(value: f64, from: &str, to: &str) -> Result<String, String> {
    let left = parse(from)?;
    let right = parse(to)?;
    if left.kind != right.kind {
        return Err("kind mismatch".to_string());
    }
    let out = convert(value, left.unit, right.unit)?;
    Ok(format!("{} {} = {} {}", trim(value), from, trim(out), to))
}

fn trim(value: f64) -> String {
    let text = format!("{value:.10}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn parse(text: &str) -> Result<Item, String> {
    let text = text.to_lowercase();
    let item = match text.as_str() {
        "mm" => Item {
            unit: Unit::Length(0.001),
            kind: Kind::Length,
        },
        "cm" => Item {
            unit: Unit::Length(0.01),
            kind: Kind::Length,
        },
        "m" => Item {
            unit: Unit::Length(1.0),
            kind: Kind::Length,
        },
        "km" => Item {
            unit: Unit::Length(1000.0),
            kind: Kind::Length,
        },
        "in" => Item {
            unit: Unit::Length(0.0254),
            kind: Kind::Length,
        },
        "ft" => Item {
            unit: Unit::Length(0.3048),
            kind: Kind::Length,
        },
        "yd" => Item {
            unit: Unit::Length(0.9144),
            kind: Kind::Length,
        },
        "mi" => Item {
            unit: Unit::Length(1609.344),
            kind: Kind::Length,
        },
        "mg" => Item {
            unit: Unit::Mass(0.001),
            kind: Kind::Mass,
        },
        "g" => Item {
            unit: Unit::Mass(1.0),
            kind: Kind::Mass,
        },
        "kg" => Item {
            unit: Unit::Mass(1000.0),
            kind: Kind::Mass,
        },
        "oz" => Item {
            unit: Unit::Mass(28.349523125),
            kind: Kind::Mass,
        },
        "lb" => Item {
            unit: Unit::Mass(453.59237),
            kind: Kind::Mass,
        },
        "b" => Item {
            unit: Unit::Data(1.0),
            kind: Kind::Data,
        },
        "kb" => Item {
            unit: Unit::Data(1000.0),
            kind: Kind::Data,
        },
        "mb" => Item {
            unit: Unit::Data(1_000_000.0),
            kind: Kind::Data,
        },
        "gb" => Item {
            unit: Unit::Data(1_000_000_000.0),
            kind: Kind::Data,
        },
        "kib" => Item {
            unit: Unit::Data(1024.0),
            kind: Kind::Data,
        },
        "mib" => Item {
            unit: Unit::Data(1_048_576.0),
            kind: Kind::Data,
        },
        "gib" => Item {
            unit: Unit::Data(1_073_741_824.0),
            kind: Kind::Data,
        },
        "ms" => Item {
            unit: Unit::Time(0.001),
            kind: Kind::Time,
        },
        "s" => Item {
            unit: Unit::Time(1.0),
            kind: Kind::Time,
        },
        "min" => Item {
            unit: Unit::Time(60.0),
            kind: Kind::Time,
        },
        "h" => Item {
            unit: Unit::Time(3600.0),
            kind: Kind::Time,
        },
        "d" => Item {
            unit: Unit::Time(86400.0),
            kind: Kind::Time,
        },
        "c" => Item {
            unit: Unit::Temp(Temp::C),
            kind: Kind::Temp,
        },
        "f" => Item {
            unit: Unit::Temp(Temp::F),
            kind: Kind::Temp,
        },
        "k" => Item {
            unit: Unit::Temp(Temp::K),
            kind: Kind::Temp,
        },
        _ => return Err("unknown unit".to_string()),
    };
    Ok(item)
}

fn convert(value: f64, from: Unit, to: Unit) -> Result<f64, String> {
    match (from, to) {
        (Unit::Length(left), Unit::Length(right)) => Ok(value * left / right),
        (Unit::Mass(left), Unit::Mass(right)) => Ok(value * left / right),
        (Unit::Data(left), Unit::Data(right)) => Ok(value * left / right),
        (Unit::Time(left), Unit::Time(right)) => Ok(value * left / right),
        (Unit::Temp(left), Unit::Temp(right)) => {
            let c = match left {
                Temp::C => value,
                Temp::F => (value - 32.0) * 5.0 / 9.0,
                Temp::K => value - 273.15,
            };
            let out = match right {
                Temp::C => c,
                Temp::F => c * 9.0 / 5.0 + 32.0,
                Temp::K => c + 273.15,
            };
            Ok(out)
        }
        _ => Err("kind mismatch".to_string()),
    }
}

async fn serve(port: u16) -> Result<(), String> {
    let app = Router::new()
        .route("/health", get(health))
        .route("/{value}/{from}/{to}", get(calc))
        .with_state(App);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listen = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|err| err.to_string())?;
    println!("http://127.0.0.1:{port}");
    axum::serve(listen, app)
        .await
        .map_err(|err| err.to_string())
}

async fn health() -> &'static str {
    "ok\n"
}

async fn calc(
    Path((value, from, to)): Path<(f64, String, String)>,
    State(_): State<App>,
) -> impl IntoResponse {
    match run(value, &from, &to) {
        Ok(text) => (StatusCode::OK, format!("{text}\n")).into_response(),
        Err(err) => (StatusCode::BAD_REQUEST, format!("{err}\n")).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::{Temp, Unit, convert, parse, run};

    #[test]
    fn length() {
        let out = run(10.0, "km", "mi").unwrap();
        assert!(out.contains("6.2137119224"));
    }

    #[test]
    fn temp() {
        let out = run(32.0, "f", "c").unwrap();
        assert_eq!(out, "32 f = 0 c");
    }

    #[test]
    fn data() {
        let out = run(1.0, "gib", "mb").unwrap();
        assert_eq!(out, "1 gib = 1073.741824 mb");
    }

    #[test]
    fn bad() {
        let out = run(1.0, "m", "kg");
        assert!(out.is_err());
    }

    #[test]
    fn parseok() {
        let out = parse("ft").unwrap();
        match out.unit {
            Unit::Length(value) => assert_eq!(value, 0.3048),
            _ => panic!("bad"),
        }
    }

    #[test]
    fn tempok() {
        let out = convert(0.0, Unit::Temp(Temp::C), Unit::Temp(Temp::K)).unwrap();
        assert_eq!(out, 273.15);
    }
}
