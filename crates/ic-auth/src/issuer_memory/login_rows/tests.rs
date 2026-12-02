use super::super::tests::completed_login;
use super::{Identity, Login, LoginRows};

struct LoginMap<'a>(&'a [Identity], &'a Login);

impl serde::Serialize for LoginMap<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|key| (key, self.1)))
    }
}

#[test]
fn checkpoint_admits_eight_distinct_keys_and_refuses_duplicates_or_overflow() {
    let issuer = completed_login();
    let login = issuer
        .accounts
        .values()
        .next()
        .unwrap()
        .logins
        .values()
        .next()
        .unwrap();
    let decode = |keys: &[Identity]| {
        let bytes = postcard::to_allocvec(&LoginMap(keys, login)).unwrap();
        crate::stable_upgrade::decode_exact::<LoginRows>(&bytes)
    };
    let keys: Vec<_> = (0..9).rev().map(|epoch| (epoch, [0; 32])).collect();
    let rows = decode(&keys[..8]).unwrap();
    assert!(rows.iter().map(|(key, _)| key).is_sorted());
    assert_eq!(rows.len(), 8);
    assert!(decode(&keys).is_err());
    assert!(decode(&[keys[0], keys[0]]).is_err());
}
