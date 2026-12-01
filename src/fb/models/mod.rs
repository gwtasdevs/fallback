derive_alias! {
  #[derive(Enum!)] = #[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    strum::AsRefStr,
    strum::EnumIter,
    strum::FromRepr,
    strum::IntoStaticStr,
  )];
}

#[derive(Enum!)]
#[repr(u32)]
pub enum ConsumableId {
  All,
  CandyCorn,
  BirthdayCupcake,
}
