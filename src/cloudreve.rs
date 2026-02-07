use anyhow::{Result, anyhow};
use reqwest::{Client, Response};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

#[derive(Clone)]
pub struct CloudreveClient {
    client: Client,
    base_url: String,
    access_token: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ApiResponse<T> {
    pub code: i32,
    pub msg: String,
    pub data: Option<T>,
}

#[derive(Debug, Deserialize)]
pub struct UserInfo {
    pub id: u64,
    pub user_name: String,
    pub nickname: String,
    pub email: String,
    pub group_id: u64,
    pub avatar: String,
    pub storage: u64,
    pub score: i32,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct FileInfo {
    pub id: String,
    pub name: String,
    pub path: String,
    pub size: u64,
    pub file_type: String,
    pub created_at: String,
    pub updated_at: String,
    pub owner: String,
}

#[derive(Debug, Deserialize)]
pub struct DirectoryInfo {
    pub id: String,
    pub name: String,
    pub path: String,
    pub parent_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize)]
pub struct CreateDirectoryRequest {
    pub path: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct UploadFileRequest {
    pub path: String,
    pub file: Vec<u8>,
}

impl CloudreveClient {
    pub fn new(base_url: String, access_token: Option<String>) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()?;

        Ok(CloudreveClient {
            client,
            base_url,
            access_token,
        })
    }

    fn build_url(&self, endpoint: &str) -> String {
        format!("{}/api/v3{}", self.base_url.trim_end_matches('/'), endpoint)
    }

    async fn request(&self, method: reqwest::Method, endpoint: &str) -> Result<Response> {
        let url = self.build_url(endpoint);
        let mut request = self.client.request(method, &url);

        if let Some(token) = &self.access_token {
            request = request.header("Authorization", format!("Bearer {}", token));
        }

        let response = request.send().await?;
        Ok(response)
    }

    async fn request_with_json<T: Serialize>(
        &self,
        method: reqwest::Method,
        endpoint: &str,
        body: &T,
    ) -> Result<Response> {
        let url = self.build_url(endpoint);
        let mut request = self.client.request(method, &url);

        if let Some(token) = &self.access_token {
            request = request.header("Authorization", format!("Bearer {}", token));
        }

        let response = request
            .json(body)
            .send()
            .await?;
        Ok(response)
    }

    pub async fn get_user_info(&self) -> Result<UserInfo> {
        let response = self.request(reqwest::Method::GET, "/user/me").await?;
        let api_response: ApiResponse<UserInfo> = response.json().await?;
        
        if api_response.code != 0 {
            return Err(anyhow!("API error: {}", api_response.msg));
        }

        api_response.data.ok_or_else(|| anyhow!("No data returned"))
    }

    pub async fn list_files(&self, path: &str) -> Result<Vec<FileInfo>> {
        let endpoint = format!("/directory{}", path);
        let response = self.request(reqwest::Method::GET, &endpoint).await?;
        let api_response: ApiResponse<Vec<FileInfo>> = response.json().await?;
        
        if api_response.code != 0 {
            return Err(anyhow!("API error: {}", api_response.msg));
        }

        Ok(api_response.data.unwrap_or_default())
    }

    pub async fn create_directory(&self, path: &str, name: &str) -> Result<DirectoryInfo> {
        let request = CreateDirectoryRequest {
            path: path.to_string(),
            name: name.to_string(),
        };
        
        let response = self.request_with_json(
            reqwest::Method::POST,
            "/directory",
            &request,
        ).await?;
        
        let api_response: ApiResponse<DirectoryInfo> = response.json().await?;
        
        if api_response.code != 0 {
            return Err(anyhow!("API error: {}", api_response.msg));
        }

        api_response.data.ok_or_else(|| anyhow!("No data returned"))
    }

    pub async fn delete_file(&self, path: &str) -> Result<()> {
        let endpoint = format!("/object{}", path);
        let response = self.request(reqwest::Method::DELETE, &endpoint).await?;
        let api_response: ApiResponse<Value> = response.json().await?;
        
        if api_response.code != 0 {
            return Err(anyhow!("API error: {}", api_response.msg));
        }

        Ok(())
    }

    pub async fn get_site_info(&self) -> Result<Value> {
        let response = self.request(reqwest::Method::GET, "/site").await?;
        let api_response: ApiResponse<Value> = response.json().await?;
        
        if api_response.code != 0 {
            return Err(anyhow!("API error: {}", api_response.msg));
        }

        Ok(api_response.data.unwrap_or_else(|| serde_json::json!({})))
    }

    pub async fn authenticate(&self, username: &str, password: &str) -> Result<String> {
        let auth_request = json!({
            "username": username,
            "password": password
        });
        
        let response = self.client
            .post(&format!("{}/api/v3/session/token", self.base_url.trim_end_matches('/')))
            .json(&auth_request)
            .send()
            .await?;
        
        let api_response: ApiResponse<Value> = response.json().await?;
        
        if api_response.code != 0 {
            return Err(anyhow!("Authentication failed: {}", api_response.msg));
        }

        let token = api_response.data
            .and_then(|data| data.get("token").and_then(|t| t.as_str()).map(String::from))
            .ok_or_else(|| anyhow!("No token in response"))?;

        Ok(token)
    }

    pub async fn upload_file(&self, path: &str, filename: &str, content: Vec<u8>) -> Result<FileInfo> {
        let form = reqwest::multipart::Form::new()
            .text("path", path.to_string())
            .part("file", reqwest::multipart::Part::bytes(content).file_name(filename.to_string()));
        
        let mut request = self.client
            .post(&format!("{}/api/v3/file/upload", self.base_url.trim_end_matches('/')))
            .multipart(form);

        if let Some(token) = &self.access_token {
            request = request.header("Authorization", format!("Bearer {}", token));
        }

        let response = request.send().await?;
        let api_response: ApiResponse<FileInfo> = response.json().await?;
        
        if api_response.code != 0 {
            return Err(anyhow!("Upload failed: {}", api_response.msg));
        }

        api_response.data.ok_or_else(|| anyhow!("No data returned"))
    }

    pub async fn rename_file(&self, old_path: &str, new_name: &str) -> Result<FileInfo> {
        let rename_request = json!({
            "action": "rename",
            "src": old_path,
            "dst": new_name
        });
        
        let response = self.request_with_json(
            reqwest::Method::PUT,
            "/object",
            &rename_request,
        ).await?;
        
        let api_response: ApiResponse<FileInfo> = response.json().await?;
        
        if api_response.code != 0 {
            return Err(anyhow!("Rename failed: {}", api_response.msg));
        }

        api_response.data.ok_or_else(|| anyhow!("No data returned"))
    }

    pub async fn move_file(&self, src_path: &str, dst_path: &str) -> Result<()> {
        let move_request = json!({
            "action": "move",
            "src": src_path,
            "dst": dst_path
        });
        
        let response = self.request_with_json(
            reqwest::Method::PUT,
            "/object",
            &move_request,
        ).await?;
        
        let api_response: ApiResponse<Value> = response.json().await?;
        
        if api_response.code != 0 {
            return Err(anyhow!("Move failed: {}", api_response.msg));
        }

        Ok(())
    }

    pub async fn copy_file(&self, src_path: &str, dst_path: &str) -> Result<()> {
        let copy_request = json!({
            "action": "copy",
            "src": src_path,
            "dst": dst_path
        });
        
        let response = self.request_with_json(
            reqwest::Method::PUT,
            "/object",
            &copy_request,
        ).await?;
        
        let api_response: ApiResponse<Value> = response.json().await?;
        
        if api_response.code != 0 {
            return Err(anyhow!("Copy failed: {}", api_response.msg));
        }

        Ok(())
    }
}