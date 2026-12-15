use crate::error::Error;
use crate::session::session_context::SessionContext;

pub trait SessionRepository: Send {
    fn load(
        &mut self,
        session_id: &str,
    ) -> impl Future<Output = Result<Option<SessionContext>, Error>> + Send;

    fn save(
        &mut self,
        session_id: &str,
        session: &SessionContext,
    ) -> impl Future<Output = Result<(), Error>> + Send;
}
