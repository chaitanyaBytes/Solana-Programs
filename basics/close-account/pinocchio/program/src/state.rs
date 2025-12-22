use pinocchio::pubkey::Pubkey;

pub struct UserState<'a> {
    pub user: Pubkey,
    pub name: &'a [u8],
}

impl<'a> UserState<'a> {
    pub fn serialized_size(&self) -> usize {
        32 + self.name.len()
    }
}
