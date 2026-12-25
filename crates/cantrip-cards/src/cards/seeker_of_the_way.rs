use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Prowess" (CR 702.108) and "Whenever you cast a noncreature spell, this creature gains lifelink until end of turn." (CR 603.2,
/// 611.2a, 702.15b).
pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::PROWESS,
        triggered(
            triggers::NONCREATURE_SPELL_YOU_CAST,
            gains_lifelink,
            "Whenever you cast a noncreature spell, this creature gains lifelink until end of turn.",
        ),
    ],
    ..oracle::SEEKER_OF_THE_WAY
};

fn gains_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::this_gains_until_end_of_turn(g, item, Keyword::Lifelink)
}
