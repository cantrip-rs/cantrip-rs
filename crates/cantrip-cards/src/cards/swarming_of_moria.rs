use cantrip_api::*;
use cantrip_mechanics::amass::amass_orcs;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a Treasure token. Amass Orcs 2." (CR 111.10a, 701.47a): the Treasure first, then the amass.
fn treasure_then_amass(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_treasure(g, item.controller)?;
    amass_orcs::<2>(g, item)
}

pub static EXTRA: &[&CardDef] = &[&tokens::ORC_ARMY, &tokens::TREASURE];

pub static CARD: CardDef = CardDef {
    spell: spell(&[], treasure_then_amass),
    ..oracle::SWARMING_OF_MORIA
};
