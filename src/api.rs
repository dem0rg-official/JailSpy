use crate::models::{Robbery, ROBLOX_PLACE_ID};
use serde_json::Value;
use std::time::Duration;

const MUFFIN_API: &str = "https://api.muffinhook.site";

pub fn muffin_request(token: &str, server_id: Option<&str>) -> Result<Value, String> {
    let url = match server_id {
        Some(id) if !id.is_empty() => {
            format!("{MUFFIN_API}/export/servers?id={}", urlencoding::encode(id))
        }
        _ => format!("{MUFFIN_API}/export/servers"),
    };

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(15))
        .timeout_write(Duration::from_secs(10))
        .build();

    let resp = agent
        .get(&url)
        .set("Authorization", &format!("Bearer {token}"))
        .set("Accept", "application/json")
        .set("User-Agent", "JailSpy")
        .call();

    match resp {
        Ok(r) => r
            .into_json::<Value>()
            .map_err(|e| format!("MuffinHook: bad JSON ({e})")),
        Err(ureq::Error::Status(code, _)) => {
            if code == 401 || code == 403 {
                Err("muffin_unauthorized".to_string())
            } else {
                Err(format!("MuffinHook HTTP {code}"))
            }
        }
        Err(ureq::Error::Transport(t)) => Err(format!("MuffinHook network error: {t}")),
    }
}

pub fn resolve_join_uri(row: &Robbery, token: &str) -> Result<Option<String>, String> {
    if row.source_id.is_empty() {
        return Ok(row.fallback_join_uri());
    }
    let info = muffin_request(token, Some(&row.source_id))?;
    let Some(obj) = info.as_object() else {
        return Ok(None);
    };
    let place = obj
        .get("placeId")
        .map(|v| match v {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            _ => ROBLOX_PLACE_ID.to_string(),
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| ROBLOX_PLACE_ID.to_string());
    let place_enc = urlencoding::encode(&place);

    if let Some(ld) = obj
        .get("launchData")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        return Ok(Some(format!(
            "roblox://experiences/start?placeId={place_enc}&launchData={}",
            urlencoding::encode(ld)
        )));
    }
    if obj.get("private").and_then(|v| v.as_bool()).unwrap_or(false) {
        if let Some(code) = obj
            .get("accessCode")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
        {
            return Ok(Some(format!(
                "roblox://navigation/share_links?code={}&type=Server",
                urlencoding::encode(code)
            )));
        }
    }
    if let Some(job) = obj
        .get("jobId")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
    {
        return Ok(Some(format!(
            "roblox://experiences/start?placeId={place_enc}&gameInstanceId={}",
            urlencoding::encode(job)
        )));
    }
    Ok(None)
}
