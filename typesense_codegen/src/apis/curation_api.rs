use crate::{
    apis::ResponseContent,
    models::{Curate, CurateResponse, CurateResponses, DeleteCurateResponse},
};

use super::{Error, configuration};

/// struct for typed errors of method [`create_key`]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CurationError {
    Status400(crate::models::ApiResponse),
    Status409(crate::models::ApiResponse),
    UnknownValue(serde_json::Value),
}

pub async fn upsert(
    configuration: &configuration::Configuration,
    collection_name: &str,
    overide_id: &str,
    overide: Curate,
) -> Result<CurateResponse, Error<CurationError>> {
    let client = &configuration.client;

    let uri_str = format!(
        "{}/collections/{collection_name}/overrides/{overide_id}",
        configuration.base_path
    );

    let mut request_builder = client.request(reqwest::Method::PUT, uri_str).json(&overide);

    if let Some(ref api_key) = configuration.api_key {
        let key = &api_key.key;
        let value = match api_key.prefix {
            Some(ref prefix) => format!("{prefix} {key}"),
            None => key.clone(),
        };

        request_builder = request_builder.header("X-TYPESENSE-API-KEY", value);
    };

    let req = request_builder.build()?;

    match client.execute(req).await {
        Ok(response) => {
            let status = response.status();
            let content = response.text().await?;

            if !status.is_client_error() && !status.is_server_error() {
                serde_json::from_str(&content).map_err(Error::from)
            } else {
                let entity: Option<CurationError> = serde_json::from_str(&content).ok();
                let error = ResponseContent {
                    status,
                    content,
                    entity,
                };
                Err(Error::ResponseError(error))
            }
        }
        Err(e) => Err(Error::Reqwest(e)),
    }
}

pub async fn retrieve(
    configuration: &configuration::Configuration,
    collection_name: &str,
    overide_id: &str,
) -> Result<CurateResponse, Error<CurationError>> {
    let client = &configuration.client;

    let uri_str = format!(
        "{}/collections/{collection_name}/overrides/{overide_id}",
        configuration.base_path
    );

    let mut request_builder = client.request(reqwest::Method::GET, uri_str);

    if let Some(ref api_key) = configuration.api_key {
        let key = &api_key.key;
        let value = match api_key.prefix {
            Some(ref prefix) => format!("{prefix} {key}"),
            None => key.clone(),
        };

        request_builder = request_builder.header("X-TYPESENSE-API-KEY", value);
    };

    let req = request_builder.build()?;

    match client.execute(req).await {
        Ok(response) => {
            let status = response.status();
            let content = response.text().await?;

            if !status.is_client_error() && !status.is_server_error() {
                serde_json::from_str(&content).map_err(Error::from)
            } else {
                let entity: Option<CurationError> = serde_json::from_str(&content).ok();
                let error = ResponseContent {
                    status,
                    content,
                    entity,
                };
                Err(Error::ResponseError(error))
            }
        }
        Err(e) => Err(Error::Reqwest(e)),
    }
}

pub async fn list(
    configuration: &configuration::Configuration,
    collection_name: &str,
) -> Result<CurateResponses, Error<CurationError>> {
    let client = &configuration.client;

    let uri_str = format!(
        "{}/collections/{collection_name}/overrides",
        configuration.base_path
    );

    let mut request_builder = client.request(reqwest::Method::GET, uri_str);

    if let Some(ref api_key) = configuration.api_key {
        let key = &api_key.key;
        let value = match api_key.prefix {
            Some(ref prefix) => format!("{prefix} {key}"),
            None => key.clone(),
        };

        request_builder = request_builder.header("X-TYPESENSE-API-KEY", value);
    };

    let req = request_builder.build()?;

    match client.execute(req).await {
        Ok(response) => {
            let status = response.status();
            let content = response.text().await?;

            if !status.is_client_error() && !status.is_server_error() {
                serde_json::from_str(&content).map_err(Error::from)
            } else {
                let entity: Option<CurationError> = serde_json::from_str(&content).ok();
                let error = ResponseContent {
                    status,
                    content,
                    entity,
                };
                Err(Error::ResponseError(error))
            }
        }
        Err(e) => Err(Error::Reqwest(e)),
    }
}

pub async fn delete(
    configuration: &configuration::Configuration,
    collection_name: &str,
    overide_id: &str,
) -> Result<DeleteCurateResponse, Error<CurationError>> {
    let client = &configuration.client;

    let uri_str = format!(
        "{}/collections/{collection_name}/overrides/{overide_id}",
        configuration.base_path
    );

    let mut request_builder = client.request(reqwest::Method::DELETE, uri_str);

    if let Some(ref api_key) = configuration.api_key {
        let key = &api_key.key;
        let value = match api_key.prefix {
            Some(ref prefix) => format!("{prefix} {key}"),
            None => key.clone(),
        };

        request_builder = request_builder.header("X-TYPESENSE-API-KEY", value);
    };

    let req = request_builder.build()?;

    match client.execute(req).await {
        Ok(response) => {
            let status = response.status();
            let content = response.text().await?;

            if !status.is_client_error() && !status.is_server_error() {
                serde_json::from_str(&content).map_err(Error::from)
            } else {
                let entity: Option<CurationError> = serde_json::from_str(&content).ok();
                let error = ResponseContent {
                    status,
                    content,
                    entity,
                };
                Err(Error::ResponseError(error))
            }
        }
        Err(e) => Err(Error::Reqwest(e)),
    }
}
