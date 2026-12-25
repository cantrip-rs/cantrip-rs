use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::BLOCKS, triggers::this_blocks_a_creature),
        effects::that_creature_doesnt_untap,
        "Whenever this creature blocks a creature, that creature doesn't untap during its controller's next untap step.",
    )],
    ..oracle::CLERIC_OF_CHILL_DEPTHS
};
