use std::marker::PhantomData;

#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(transparent)]
pub struct FakeArrayIter<T>(pub T);

#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(transparent)]
pub struct FakeObjectIter<T>(pub T);

impl<T> IntoIterator for FakeArrayIter<T> {
    type Item = cjson::values::Never;
    type IntoIter = NeverIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        panic!("FakeArrayIter::into_iter should never be called")
    }
}

impl<T> IntoIterator for FakeObjectIter<T> {
    type Item = (&'static str, cjson::values::Never);
    type IntoIter = NeverIter<Self::Item>;

    fn into_iter(self) -> Self::IntoIter {
        panic!("FakeObjectIter::into_iter should never be called")
    }
}

enum Never {}
pub struct NeverIter<T>(Never, PhantomData<fn() -> T>);

impl<T> Iterator for NeverIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        match self.0 {}
    }
}
