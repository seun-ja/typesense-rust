#[derive(Serialize)]
pub struct Curate {
    rule: Rule,
    includes: Vec<Include>,
    excludes: Vec<Exclude>,
}

#[derive(Serialize, Deserialize)]
pub struct CurateResponse {
    id: String,
    rule: Rule,
    includes: Vec<Include>,
    excludes: Vec<Exclude>,
}

#[derive(Serialize, Deserialize)]
pub struct CurateResponses {
    overrides: Vec<CurateResponse>,
}

#[derive(Serialize, Deserialize)]
pub struct DeleteCurateResponse {
    id: String,
}

#[derive(Serialize, Deserialize)]
pub struct Rule {
    query: String,
    r#match: String,
}

#[derive(Serialize, Deserialize)]
pub struct Include {
    id: String,
    position: String,
}

#[derive(Serialize, Deserialize)]
pub struct Exclude {
    id: String,
}
