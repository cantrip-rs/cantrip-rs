use cantrip_api::*;
use cantrip_mechanics::{combat, scavenge};
use cantrip_oracle as oracle;

pub static CARD: CardDef = CardDef {
    abilities: &[scavenge::ability(
        mana("{3}{G}{G}"),
        "Scavenge {3}{G}{G} ({3}{G}{G}, Exile this card from your graveyard: Put a number of +1/+1 counters equal to this card's power on target creature. Scavenge only as a sorcery.)",
    )],
    block_requirements: &[combat::all_creatures_able_to_block_this_do_so],
    ..oracle::GOLGARI_DECOY
};
