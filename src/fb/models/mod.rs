use serde::{Deserialize, Serialize};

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
#[derive(Eq, Hash, Serialize, Deserialize)]
#[repr(u32)]
pub enum ConsumableId {
  Alcohol,
  ArmorOfSalvation,
  BirthdayCupcake,
  BlueRockCandy,
  BowlOfSkalefinSoup,
  CandyApple,
  CandyCorn,
  DrakeKabob,
  EssenceOfCelerity,
  GoldenEgg,
  GrailOfMight,
  GreenRockCandy,
  LunarFortune,
  MoraleBoost5,
  MoraleBoost10,
  OutpostSpeedBoost,
  PahnaiSalad,
  RedRockCandy,
  SliceOfPumpkinPie,
  WarSupply,
}
