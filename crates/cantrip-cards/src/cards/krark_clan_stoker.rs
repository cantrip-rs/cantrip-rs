use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "{T}, Sacrifice an artifact: Add {R}{R}." (CR 605.1a): tapping and sacrificing are the costs, so the mana is added at once,
/// and the artifact sacrificed may be any the controller has, this creature included only if it is an artifact (CR 701.21a).
pub static CARD: CardDef = CardDef {
    abilities: &[mana_ability(
        TAP.and(sacrifice(1, targets::filters::artifact)),
        add_n(Mana::R, 2),
        "{T}, Sacrifice an artifact: Add {R}{R}.",
    )],
    ..oracle::KRARK_CLAN_STOKER
};
