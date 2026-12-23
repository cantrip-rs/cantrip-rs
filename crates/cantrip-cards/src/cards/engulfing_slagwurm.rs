use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Destroy that creature. You gain life equal to that creature's toughness." (CR 119.3, 608.2h): the destroy first, then the life
/// read from the creature as it last existed, so an indestructible creature still counts.
fn destroy_subject_and_gain_its_toughness(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::destroy_subject(g, item)?;
    effects::gain_life_equal_to_subject_toughness(g, item)
}

/// "Whenever this creature blocks or becomes blocked by a creature, destroy that creature. You gain life equal to that creature's
/// toughness." (CR 509.3b, 509.3d).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::blocks_or_becomes_blocked),
        destroy_subject_and_gain_its_toughness,
        "Whenever this creature blocks or becomes blocked by a creature, destroy that creature. You gain life equal to that creature's toughness.",
    )],
    ..oracle::ENGULFING_SLAGWURM
};
