use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CreateWorkspace {
    pub name: String,
    pub slug: String,
    // No `plan`: a client-sent plan is ignored (serde skips unknown fields).
}

#[derive(Debug, Deserialize)]
pub struct UpdateWorkspace {
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct InviteMember {
    pub email: String,
    pub role: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateMemberRole {
    pub role: String,
}
