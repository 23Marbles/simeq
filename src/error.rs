use num::bigint::ParseBigIntError;
use num_rational::ParseRatioError;

#[derive(Debug, thiserror::Error, Clone, PartialEq)]
pub enum EquationParseError {
    #[error("tried to divide by zero when parsing")]
    DivisionByZero,
    #[error("no right hand side to the equation")]
    NoRhs,
    #[error("did not expect end of input after `{0}`")]
    UnexpectedEofAfterChar(char),
    #[error("no input")]
    EmptyInput,
    #[error("unterminated bracket")]
    UnterminatedBracket,
    #[error("unexpected character `{0}`")]
    UnexpectedChar(char),
    #[error("last term cycle consumed no text")]
    StaleTermLoop,
    #[error("cannot have variable multipliers in a linear equation system")]
    VariableCoefficient,

    #[error(transparent)]
    ParseRatio(#[from] ParseRatioError),
    #[error(transparent)]
    ParseBigInt(#[from] ParseBigIntError),
}
