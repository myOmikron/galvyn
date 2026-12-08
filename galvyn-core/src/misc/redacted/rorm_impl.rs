use rorm::conditions::Value;
use rorm::db::row::RowError;
use rorm::db::sql::value::NullType;
use rorm::fields::traits::FieldColumns;
use rorm::fields::traits::FieldType;
use rorm::fields::traits::into_value::IntoValue;
use rorm::fields::traits::simple::SimpleFieldEq;
use rorm::fields::traits::simple::SimpleFieldIn;
use rorm::fields::traits::simple::SimpleFieldLike;
use rorm::fields::traits::simple::SimpleFieldOrd;

use crate::misc::redacted::Redacted;

impl<T: FieldType> FieldType for Redacted<T> {
    type Columns = T::Columns;
    const NULL: FieldColumns<Self, NullType> = T::NULL;

    fn into_values<'a>(self) -> FieldColumns<Self, Value<'a>> {
        self.sensitive.into_values()
    }

    fn as_values(&self) -> FieldColumns<Self, Value<'_>> {
        self.sensitive.as_values()
    }

    type GetNames = T::GetNames;
    type GetAnnotations = T::GetAnnotations;

    fn decode(row: &rorm::Row, index: usize) -> Result<Self, RowError<'static>> {
        T::decode(row, index).map(Self::new)
    }
}

impl<'a, T: IntoValue<'a>> IntoValue<'a> for Redacted<T> {
    fn into_value(self) -> Value<'a> {
        self.sensitive.into_value()
    }
}

impl<Rhs, T: SimpleFieldEq<Rhs>> SimpleFieldEq<Redacted<Rhs>> for Redacted<T> {}
impl<Rhs, T: SimpleFieldOrd<Rhs>> SimpleFieldOrd<Redacted<Rhs>> for Redacted<T> {}
impl<Rhs, T: SimpleFieldLike<Rhs>> SimpleFieldLike<Redacted<Rhs>> for Redacted<T> {}
impl<Rhs, T: SimpleFieldIn<Rhs>> SimpleFieldIn<Redacted<Rhs>> for Redacted<T> {}
