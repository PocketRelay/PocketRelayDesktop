use tdf::TdfSerialize;

/// Structure for the default response to offline game reporting
pub struct GameReportResponse;

impl TdfSerialize for GameReportResponse {
    fn serialize<S: tdf::TdfSerializer>(&self, w: &mut S) {
        w.tag_var_int_list_empty(b"DATA");
        w.tag_zero(b"EROR");
        w.tag_zero(b"FNL");
        w.tag_zero(b"GHID");
        w.tag_zero(b"GRID");
    }
}
