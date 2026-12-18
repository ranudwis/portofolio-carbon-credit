//! `project` endpoints.

use indexed_db_futures::prelude::*;
use wasm_bindgen::prelude::*;

use crate::db::connection;
use crate::entity::{carbon_category, project, project_component, tenant, GeoPoint};
use crate::error::{api_error, to_js};

/// A project component with its project/category names and GPS polygon, ready
/// to plot on a map.
#[wasm_bindgen(getter_with_clone, js_name = ProjectMapArea)]
#[derive(Debug, Clone)]
pub struct ProjectMapArea {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub name: String,
    pub carbon_category_id: String,
    pub carbon_category_name: String,
    pub area: Vec<GeoPoint>,
}

/// `GET /tenant/{tenant_id}/project-map`
#[wasm_bindgen(js_name = listProjectMap)]
pub async fn list_project_map(tenant_id: String) -> Result<Vec<ProjectMapArea>, JsValue> {
    let db = connection().await?;

    let tenant_tx = db.transaction(tenant::STORE.name).build().map_err(to_js)?;
    let tenant_store = tenant_tx.object_store(tenant::STORE.name).map_err(to_js)?;
    let found: Option<tenant::Model> = tenant_store
        .get(tenant_id.clone())
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?;
    if found.is_none() {
        return Err(api_error(404, "tenant not found"));
    }

    let tx = db
        .transaction([
            project::STORE.name,
            project_component::STORE.name,
            carbon_category::STORE.name,
        ])
        .build()
        .map_err(to_js)?;

    let project_store = tx.object_store(project::STORE.name).map_err(to_js)?;
    let projects: Vec<project::Model> = project_store
        .get_all::<project::Model>()
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_js)?;

    let component_store = tx
        .object_store(project_component::STORE.name)
        .map_err(to_js)?;
    let components: Vec<project_component::Model> = component_store
        .get_all::<project_component::Model>()
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_js)?;

    let category_store = tx
        .object_store(carbon_category::STORE.name)
        .map_err(to_js)?;
    let categories: Vec<carbon_category::Model> = category_store
        .get_all::<carbon_category::Model>()
        .serde()
        .map_err(to_js)?
        .await
        .map_err(to_js)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(to_js)?;

    let projects: Vec<project::Model> = projects
        .into_iter()
        .filter(|row| row.tenant_id == tenant_id)
        .collect();

    let mut areas = Vec::new();
    for component in components {
        let Some(project) = projects
            .iter()
            .find(|project| project.id == component.project_id)
        else {
            continue;
        };
        if component.area.len() < 3 {
            continue;
        }
        let category_name = categories
            .iter()
            .find(|category| category.id == component.carbon_category_id)
            .map(|category| category.name.clone())
            .unwrap_or_default();
        areas.push(ProjectMapArea {
            id: component.id,
            project_id: project.id.clone(),
            project_name: project.name.clone(),
            name: component.name,
            carbon_category_id: component.carbon_category_id,
            carbon_category_name: category_name,
            area: component.area,
        });
    }

    areas.sort_by(|a, b| {
        a.project_name
            .to_lowercase()
            .cmp(&b.project_name.to_lowercase())
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });

    Ok(areas)
}
