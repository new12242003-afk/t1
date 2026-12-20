/// A permission the API checks by name. Codes match the rows of `app.permissions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Permission {
    DashboardRead,
    OrgRead,
    StaffDirectoryRead,
    StaffProfessionalRead,
    ExportDirectory,
    ExportProfessional,
}

impl Permission {
    /// The code stored in the database.
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::DashboardRead => "dashboard.read",
            Self::OrgRead => "org.read",
            Self::StaffDirectoryRead => "staff.directory.read",
            Self::StaffProfessionalRead => "staff.professional.read",
            Self::ExportDirectory => "export.directory",
            Self::ExportProfessional => "export.professional",
        }
    }
}
