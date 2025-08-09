Verificador de Rede em RustUma ferramenta de linha de comando simples e eficiente, escrita em Rust, para verificar a disponibilidade de hosts e portas em uma rede. O programa lê uma lista de endereços IP ou domínios de um arquivo de configuração ips.toml, verifica se estão online usando ping e, opcionalmente, testa se uma lista de portas TCP está aberta.✨ RecursosConfiguração Simples: Defina os alvos em um arquivo ips.toml de fácil leitura.Verificação de Status (Ping): Usa o comando ping nativo do sistema para determinar se um host está respondendo.Verificação de Portas (Opcional): Se ativado, testa a conexão TCP em uma lista de portas configuráveis.Processamento Paralelo: Utiliza a crate rayon para executar as verificações de múltiplos hosts e portas em paralelo, garantindo alta velocidade.Interface de Linha de Comando: Construído com clap para uma interação clara e amigável.🚀 Como UsarPré-requisitosRust: É necessário ter o Rust e o Cargo instalados.1. ConfiguraçãoCrie um arquivo chamado ips.toml na raiz do projeto com a seguinte estrutura:# Lista de endereços IP ou domínios para verificar.
ips = [
    "8.8.8.8",
    "1.1.1.1",
    "github.com",
    "192.168.1.1",
    "10.0.0.99"
]

# Lista de portas para verificar se a flag --check-ports for usada.
ports = [
    80,
    443,
    22,
    8080
]
2. ExecuçãoAbra o terminal na pasta do projeto e execute um dos seguintes comandos:A) Para verificar apenas o status (ping):cargo run -- --file ips.toml
B) Para verificar o status E as portas abertas:cargo run -- --file ips.toml --check-ports
Exemplo de SaídaIniciando verificação de rede...
- Verificando IP: 8.8.8.8
- Verificando IP: github.com
...

--- Resultados ---
IP: 8.8.8.8         | Status: [ONLINE] | Portas Abertas: 443
IP: 1.1.1.1         | Status: [ONLINE] | Portas Abertas: 80, 443, 8080
IP: github.com      | Status: [ONLINE] | Portas Abertas: 443, 22
IP: 192.168.1.1     | Status: [ONLINE] | Portas Abertas: 80, 443
IP: 10.0.0.99       | Status: [OFFLINE]
📄 LicençaEste projeto está licenciado sob a Licença MIT. Veja o arquivo LICENSE para mais detalhes.
