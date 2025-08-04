use std::fs;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::process::{Command, Stdio};
use std::time::Duration;
use clap::Parser;
use rayon::prelude::*;
use serde::Deserialize;
use serde_derive::Deserialize;
/// Define a estrutura para os argumentos da linha de comando
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Caminho para o arquivo TOML de configuração
    #[arg(short, long)]
    file: String,

    /// Ativa a verificação de portas (opcional)
    #[arg(short, long)]
    check_ports: bool,
}

/// Define a estrutura que corresponde ao conteúdo do arquivo TOML
#[derive(Deserialize, Debug)]
struct Config {
    ips: Vec<String>,
    ports: Option<Vec<u16>>,
}

/// Representa o resultado da verificação para um único IP
struct IpStatus {
    ip: String,
    is_online: bool,
    open_ports: Option<Vec<u16>>,
}

/// Função para verificar se um host está online via ping.
/// Utiliza o comando ping do sistema operacional para portabilidade.
fn is_host_online(ip: &str) -> bool {
    // Determina o comando de ping com base no sistema operacional
    let command = if cfg!(target_os = "windows") {
        ("ping", vec!["-n", "1", "-w", "1000", ip])
    } else {
        // Para Linux, macOS, etc.
        ("ping", vec!["-c", "1", "-W", "1", ip])
    };

    // Executa o comando de ping
    let status = Command::new(command.0)
        .args(command.1)
        .stdout(Stdio::null()) // Oculta a saída padrão
        .stderr(Stdio::null()) // Oculta a saída de erro
        .status();

    // Retorna true se o comando foi executado com sucesso (exit code 0)
    match status {
        Ok(exit_status) => exit_status.success(),
        Err(_) => false,
    }
}

/// Função para verificar se uma porta específica está aberta em um IP.
fn is_port_open(ip: &str, port: u16) -> bool {
    // Tenta resolver o endereço IP
    let Ok(mut addrs) = (ip, port).to_socket_addrs() else { return false; };

    // Pega o primeiro endereço resolvido
    if let Some(addr) = addrs.next() {
        // Tenta conectar com um timeout de 2 segundos
        TcpStream::connect_timeout(&addr, Duration::from_secs(2)).is_ok()
    } else {
        false
    }
}

fn main() {
    // Parse os argumentos da linha de comando
    let args = Args::parse();

    // Lê o arquivo de configuração
    let toml_content = match fs::read_to_string(&args.file) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Erro ao ler o arquivo '{}': {}", args.file, e);
            return;
        }
    };

    // Parse o conteúdo TOML para a struct Config
    let config: Config = match toml::from_str(&toml_content) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("Erro ao parsear o arquivo TOML: {}", e);
            return;
        }
    };

    println!("Iniciando verificação de rede...");

    // Processa os IPs em paralelo usando Rayon
    let results: Vec<IpStatus> = config.ips.par_iter().map(|ip| {
        println!("- Verificando IP: {}", ip);
        let is_online = is_host_online(ip);
        let mut open_ports = None;

        // Se o host estiver online e a flag --check-ports for passada...
        if is_online && args.check_ports {
            if let Some(ports_to_check) = &config.ports {
                // Verifica as portas em paralelo também
                let ports: Vec<u16> = ports_to_check
                    .par_iter()
                    .filter(|&&port| is_port_open(ip, port))
                    .cloned()
                    .collect();
                open_ports = Some(ports);
            }
        }

        IpStatus {
            ip: ip.clone(),
            is_online,
            open_ports,
        }
    }).collect();

    println!("\n--- Resultados ---");

    // Exibe os resultados
    for status in results {
        let online_status = if status.is_online {
            "\x1B[32m[ONLINE]\x1B[0m" // Verde
        } else {
            "\x1B[31m[OFFLINE]\x1B[0m" // Vermelho
        };

        print!("IP: {:<15} | Status: {}", status.ip, online_status);

        if let Some(ports) = status.open_ports {
            if ports.is_empty() {
                print!(" | Portas Abertas: Nenhuma das especificadas");
            } else {
                let port_list: String = ports.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", ");
                print!(" | \x1B[32mPortas Abertas: {}\x1B[0m", port_list);
            }
        }
        println!(); // Nova linha para o próximo resultado
    }
}

