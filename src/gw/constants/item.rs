#![expect(dead_code, non_upper_case_globals)]

pub mod consumables {
  pub const DrakeKabob: u32 = 17060;
  pub const BowlOfSkalefinSoup: u32 = 17061;
  pub const PahnaiSalad: u32 = 17062;
  pub const BirthdayCupcake: u32 = 22269;
  pub const GoldenEgg: u32 = 22752;
  pub const CandyApple: u32 = 28431;
  pub const CandyCorn: u32 = 28432;
  pub const SliceOfPumpkinPie: u32 = 28436;
  pub const BlueRockCandy: u32 = 31151;
  pub const GreenRockCandy: u32 = 31152;
  pub const RedRockCandy: u32 = 31153;
  pub const WarSupply: u32 = 35121;
  pub const EmpoweringFeast: u32 = 38618;
  pub const LunarFortunePig: u32 = 29424;
  pub const LunarFortuneRat: u32 = 29425;
  pub const LunarFortuneOx: u32 = 29426;
  pub const LunarFortuneTiger: u32 = 29427;
  pub const LunarFortuneRabbit: u32 = 29428;
  pub const LunarFortuneDragon: u32 = 29429;
  pub const LunarFortuneSnake: u32 = 29430;
  pub const LunarFortuneHorse: u32 = 29431;
  pub const LunarFortuneSheep: u32 = 29432;
  pub const LunarFortuneMonkey: u32 = 29433;
  pub const LunarFortuneRooster: u32 = 29434;
  pub const LunarFortuneDog: u32 = 29435;
  pub const EssenceOfCelerity: u32 = 24859;
  pub const ArmorOfSalvation: u32 = 24860;
  pub const GrailOfMight: u32 = 24861;
  pub const HeroesTrifecta: u32 = 38619;

  // alcohol level-1
  pub const HuntersAle: u32 = 910;
  pub const DwarvenAle: u32 = 5585;
  pub const WitchsBrew: u32 = 6049;
  pub const VialOfAbsinthe: u32 = 6367;
  pub const Eggnog: u32 = 6375;
  pub const BottleOfRiceWine: u32 = 15477;
  pub const ZehtukasJug: u32 = 19171;
  pub const BottleOfJuniberryGin: u32 = 19172;
  pub const BottleOfVabbianWine: u32 = 19173;
  pub const ShamrockAle: u32 = 22190;
  pub const HardAppleCider: u32 = 28435;

  // alcohol level-5
  pub const FlaskOfFirewater: u32 = 2513;
  pub const SpikedEggnog: u32 = 6366;
  pub const AgedDwarvenAle: u32 = 24593;
  pub const Grog: u32 = 30855;
  pub const AgedHuntersAle: u32 = 31145;
  pub const KegOfAgedHuntersAle: u32 = 31146;
  pub const KrytanBrandy: u32 = 35124;
  pub const BattleIsleIcedTea: u32 = 36682;

  // death penalty removal
  pub const PeppermintCandyCane: u32 = 6370;
  pub const RefinedJelly: u32 = 19039;
  pub const WintergreenCandyCane: u32 = 21488;
  pub const FourLeafClover: u32 = 22191; // party-wide
  pub const OathOfPurity: u32 = 30206; // party-wide
  pub const ShiningBladeRations: u32 = 35127;

  // morale
  pub const ElixirOfValor: u32 = 21227; // party-wide
  pub const RainbowCandyCane: u32 = 21489; // party-wide
  pub const PowerstoneOfCourage: u32 = 24862; // party-wide
  pub const Honeycomb: u32 = 26784; // party-wide
  pub const PumpkinCookie: u32 = 28433;
  pub const SealOfTheDragonEmpire: u32 = 30211; // party-wide

  // outpost speed boosts 50%
  pub const SugaryBlueDrink: u32 = 21812;
  pub const ChocolateBunny: u32 = 22644;
  // DeliciousCake = , // 50 sweet-tooth points
  pub const MinisTreatOfPurity: u32 = 30208;

  // outpost speed boosts 25%
  pub const RedBeanCake: u32 = 15479;
  pub const CremeBrulee: u32 = 15528;
  pub const MandragorRootCake: u32 = 19170;
  pub const Fruitcake: u32 = 21492;
  pub const JarOfHoney: u32 = 31150;
  pub const KrytalLokum: u32 = 35125;
}

pub mod minipets {
  pub const MiniatureDhuum: u32 = 23822;
  pub const MiniatureRiftWarden: u32 = 36651;
  // pub const MiniatureGuildLord: u32 = ;
  // pub const MiniatureGhostlyPriest: u32 = ;
  // pub const MiniatureHighPriestZhang: u32 = ;
}

pub mod misc {
  pub const GhostInTheBox: u32 = 6368;
  pub const ResScroll: u32 = 26501;
  pub const Mobstopper: u32 = 32558;
  pub const PurveyorsBell: u32 = 3862;
}

pub mod summons {
  pub const GhastlySummoningStone: u32 = 32557;
  pub const LegionnaireSummoningCrystal: u32 = 37810;
  pub const TenguSupportFlare: u32 = 30209;
  pub const ImperialGuardReinforcementOrder: u32 = 30210;
  pub const ShiningBladeWarHorn: u32 = 35126;
  pub const MysticalSummoningStone: u32 = 30960;
  pub const JaditeSummoningStone: u32 = 30966;
  // pub const CrackedAscalonianWarHorn: u32 = ;
  // pub const CrackedAscalonianWarHornUnique: u32 = ;
  // pub const AmberSummoningStone: u32 = ;
  // pub const ArcticSummoningStone: u32 = ;
  // pub const SummoningStone: u32 = ;
  // pub const AutomatonSummoningStone: u32 = ;
  // pub const CelestialSummoningStone: u32 = ;
  // pub const ChitinousSummoningStone: u32 = ;
  // pub const DemonicSummoningStone: u32 = ;
  // pub const FossilizedSummoningStone: u32 = ;
  // pub const FrostySummoningStone: u32 = ;
  // pub const GelatinousSummoningStone: u32 = ;
  // pub const IgneousSummoningStone: u32 = ;
  // pub const MercantileSummoningStone: u32 = ;
  // pub const MischievousSummoningStone: u32 = ;
  // pub const MysteriousSummoningStone: u32 = ;
  // pub const ZaishenSummoningStone: u32 = ;
}
