use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{G}"),
        effects::deals_to_each_creature_with_flying_and_each_player::<1>,
        "{G}: This creature deals 1 damage to each creature with flying and each player. Any player may activate this ability.",
    ).any_player_may_activate()],
    ..oracle::IFH_B_FF_EFREET
};
