use thiserror::Error;


#[derive(Error,Debug)]

pub enum AuroraError {


#[error("system error")]
System,


#[error("agent error")]
Agent,


}