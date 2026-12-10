use std::process::Command;

// INFO: Lightweight container status descriptor parsed from Docker or Podman CLI output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContainerInfo {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub ports: String,
}

// INFO: Modular container monitoring helper isolated from terminal core.
pub struct ContainerMonitor;

impl ContainerMonitor {
    pub fn list_containers() -> Vec<ContainerInfo> {
        for bin in ["docker", "podman"] {
            if let Ok(out) = Command::new(bin)
                .args([
                    "ps",
                    "--format",
                    "{{.ID}}\t{{.Names}}\t{{.Image}}\t{{.Status}}\t{{.Ports}}",
                ])
                .output()
                && out.status.success()
            {
                let text = String::from_utf8_lossy(&out.stdout);
                return Self::parse_ps_output(&text);
            }
        }
        Vec::new()
    }

    pub fn parse_ps_output(output: &str) -> Vec<ContainerInfo> {
        output
            .lines()
            .filter_map(|line| {
                let parts: Vec<&str> = line.split('\t').collect();
                if parts.len() < 4 {
                    return None;
                }
                Some(ContainerInfo {
                    id: parts[0].trim().to_string(),
                    name: parts[1].trim().to_string(),
                    image: parts[2].trim().to_string(),
                    status: parts[3].trim().to_string(),
                    ports: parts.get(4).copied().unwrap_or("").trim().to_string(),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_docker_ps_output() {
        let sample = "a1b2c3d4e5f6\tapi_db\tpostgres:16\tUp 2 hours\t5432/tcp\n";
        let list = ContainerMonitor::parse_ps_output(sample);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "api_db");
        assert_eq!(list[0].image, "postgres:16");
        assert_eq!(list[0].ports, "5432/tcp");
    }
}
