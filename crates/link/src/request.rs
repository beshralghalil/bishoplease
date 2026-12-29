use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{Error, Line};

/// Goes up when the devices would no longer understand each other.
const VERSION: u32 = 2;

/// What the device that connects wants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Request {
    /// To use its engine. The line then carries UCI.
    Engine,
    /// To have the same games and training on both.
    Sync,
    /// To play a game.
    Game,
}

impl Line {
    /// Asks for something and waits for the first answer.
    pub fn ask<T: DeserializeOwned>(&mut self, request: Request) -> Result<T, Error> {
        self.send(&(VERSION, request))?;
        self.hear()
    }

    /// An answer that may be a refusal.
    pub fn hear<T: DeserializeOwned>(&mut self) -> Result<T, Error> {
        self.receive::<Result<T, String>>()?.map_err(Error::Refused)
    }

    pub fn refuse(&mut self, reason: &impl ToString) -> Result<(), Error> {
        self.send(&Err::<(), _>(reason.to_string()))
    }

    /// The other side of `ask`. Refuses apps of another version by itself.
    pub fn request(&mut self) -> Result<Request, Error> {
        let (version, request) = self.receive::<(u32, serde_json::Value)>()?;
        if version == VERSION {
            return Ok(serde_json::from_value(request)?);
        }
        let reason = "The two devices have different versions of the app. Update it on both.";
        self.refuse(&reason)?;
        Err(Error::Refused(reason.into()))
    }
}
