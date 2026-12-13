use crate::fb::models::ConsumableId;

pub const fn get_texture_asset_id(consumable_id: &ConsumableId) -> &'static str {
  match consumable_id {
    ConsumableId::Alcohol => "consumables/Alcohol.png",
    ConsumableId::ArmorOfSalvation => "consumables/ArmorOfSalvation.png",
    ConsumableId::BirthdayCupcake => "consumables/BirthdayCupcake.png",
    ConsumableId::BlueRockCandy => "consumables/BlueRockCandy.png",
    ConsumableId::BowlOfSkalefinSoup => "consumables/BowlOfSkalefinSoup.png",
    ConsumableId::CandyApple => "consumables/CandyApple.png",
    ConsumableId::CandyCorn => "consumables/CandyCorn.png",
    ConsumableId::DrakeKabob => "consumables/DrakeKabob.png",
    ConsumableId::EssenceOfCelerity => "consumables/EssenceOfCelerity.png",
    ConsumableId::GoldenEgg => "consumables/GoldenEgg.png",
    ConsumableId::GrailOfMight => "consumables/GrailOfMight.png",
    ConsumableId::GreenRockCandy => "consumables/GreenRockCandy.png",
    ConsumableId::LunarFortune => "consumables/LunarFortune.png",
    ConsumableId::MoraleBoost5 => "consumables/MoraleBoost5.png",
    ConsumableId::MoraleBoost10 => "consumables/MoraleBoost10.png",
    ConsumableId::OutpostSpeedBoost => "consumables/OutpostSpeedBoost.png",
    ConsumableId::PahnaiSalad => "consumables/PahnaiSalad.png",
    ConsumableId::RedRockCandy => "consumables/RedRockCandy.png",
    ConsumableId::SliceOfPumpkinPie => "consumables/SliceOfPumpkinPie.png",
    ConsumableId::WarSupply => "consumables/WarSupply.png",
  }
}
