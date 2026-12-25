use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::triggers::DEALS_COMBAT_DAMAGE_TO_A_CREATURE;
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    // "This creature can't block." (CR 509.1b, 604.1)
    keywords: Keywords::of(&[Keyword::CantBlock]),
    // "Whenever this creature deals combat damage to a creature, destroy that creature. It can't be regenerated." (CR 603.2,
    // 701.8, 701.19c): the shared `effects::destroy_subject_no_regen`, which Mephitic Ooze prints too.
    abilities: &[triggered(DEALS_COMBAT_DAMAGE_TO_A_CREATURE, effects::destroy_subject_no_regen, "Whenever this creature deals combat damage to a creature, destroy that creature. It can't be regenerated.")],
    ..oracle::DRIPPING_DEAD
};
