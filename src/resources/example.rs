use async_trait::async_trait;
use color_eyre::Result;
use ratatui::style::{Color, Style};

use crate::config::Context;
use crate::scope::{Cell, Column, DetailContent, FetchResult, ResourceScope};

#[derive(Debug, Clone)]
pub struct ExampleItem {
    pub name: String,
    pub status: String,
    pub cpu: String,
    pub memory: String,
    pub age: String,
}

pub struct ExampleScope;

#[async_trait]
impl ResourceScope for ExampleScope {
    type Item = ExampleItem;

    fn name(&self) -> &str {
        "example"
    }

    fn short_names(&self) -> Vec<&str> {
        vec!["ex", "examples"]
    }

    fn columns(&self) -> Vec<Column> {
        vec![
            Column::new("NAME", 20).with_weight(3),
            Column::new("STATUS", 10),
            Column::new("CPU", 8),
            Column::new("MEMORY", 10),
            Column::new("AGE", 8),
        ]
    }

    fn render_row(&self, item: &Self::Item) -> Vec<Cell> {
        let status_style = match item.status.as_str() {
            "Running" => Style::default().fg(Color::Green),
            "Pending" => Style::default().fg(Color::Yellow),
            "Failed" => Style::default().fg(Color::Red),
            _ => Style::default(),
        };

        vec![
            Cell::new(&item.name),
            Cell::styled(&item.status, status_style),
            Cell::new(&item.cpu),
            Cell::new(&item.memory),
            Cell::new(&item.age),
        ]
    }

    fn sort_key(&self, item: &Self::Item, col: usize) -> String {
        match col {
            0 => item.name.clone(),
            1 => item.status.clone(),
            2 => item.cpu.clone(),
            3 => item.memory.clone(),
            4 => item.age.clone(),
            _ => String::new(),
        }
    }

    fn describe(&self, item: &Self::Item) -> Option<DetailContent> {
        let yaml = format!(
            "\
apiVersion: v1
kind: Pod
metadata:
  name: {}
  namespace: default
  labels:
    app: {}
spec:
  containers:
    - name: main
      resources:
        requests:
          cpu: {}
          memory: {}
status:
  phase: {}
  startTime: \"2025-01-01T00:00:00Z\"
  conditions:
    - type: Ready
      status: \"{}\"
    - type: Initialized
      status: \"True\"
  containerStatuses:
    - name: main
      ready: {}
      restartCount: 0
      state:
        running:
          startedAt: \"2025-01-01T00:00:00Z\"",
            item.name,
            item.name.split('-').next().unwrap_or(&item.name),
            item.cpu,
            item.memory,
            item.status,
            if item.status == "Running" { "True" } else { "False" },
            item.status == "Running",
        );
        Some(DetailContent::Yaml(yaml))
    }

    async fn fetch(
        &self,
        _ctx: &Context,
        _page_token: Option<&str>,
    ) -> Result<FetchResult<Self::Item>> {
        let items = vec![
            ExampleItem {
                name: "web-server-7d4b8c".to_string(),
                status: "Running".to_string(),
                cpu: "125m".to_string(),
                memory: "256Mi".to_string(),
                age: "3d".to_string(),
            },
            ExampleItem {
                name: "api-gateway-9f2a1e".to_string(),
                status: "Running".to_string(),
                cpu: "250m".to_string(),
                memory: "512Mi".to_string(),
                age: "5d".to_string(),
            },
            ExampleItem {
                name: "worker-batch-1c3d5f".to_string(),
                status: "Pending".to_string(),
                cpu: "50m".to_string(),
                memory: "128Mi".to_string(),
                age: "1h".to_string(),
            },
            ExampleItem {
                name: "cache-redis-4e6a8b".to_string(),
                status: "Running".to_string(),
                cpu: "100m".to_string(),
                memory: "1Gi".to_string(),
                age: "10d".to_string(),
            },
            ExampleItem {
                name: "db-postgres-2b7c9d".to_string(),
                status: "Running".to_string(),
                cpu: "500m".to_string(),
                memory: "2Gi".to_string(),
                age: "30d".to_string(),
            },
            ExampleItem {
                name: "scheduler-cron-8f1e3a".to_string(),
                status: "Failed".to_string(),
                cpu: "25m".to_string(),
                memory: "64Mi".to_string(),
                age: "2h".to_string(),
            },
            ExampleItem {
                name: "ingress-nginx-5d9b2c".to_string(),
                status: "Running".to_string(),
                cpu: "75m".to_string(),
                memory: "192Mi".to_string(),
                age: "15d".to_string(),
            },
            ExampleItem {
                name: "metrics-prom-3a7f6e".to_string(),
                status: "Running".to_string(),
                cpu: "200m".to_string(),
                memory: "384Mi".to_string(),
                age: "7d".to_string(),
            },
            ExampleItem {
                name: "logger-fluentd-6c2d8a".to_string(),
                status: "Running".to_string(),
                cpu: "150m".to_string(),
                memory: "320Mi".to_string(),
                age: "12d".to_string(),
            },
            ExampleItem {
                name: "queue-rabbitmq-1e4b7c".to_string(),
                status: "Pending".to_string(),
                cpu: "300m".to_string(),
                memory: "768Mi".to_string(),
                age: "30m".to_string(),
            },
        ];

        Ok(FetchResult {
            items,
            next_page: None,
        })
    }
}
