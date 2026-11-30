use cantrip_api::*;
use cantrip_mechanics::chosen_type::your_creatures_spells_and_cards;
use cantrip_mechanics::statics::all_creature_types;
use cantrip_mechanics::tokens::{self, SHAPESHIFTER_2_2_BLUE};
use cantrip_oracle as oracle;

/// "{3}, {T}: Create a 2/2 blue Shapeshifter creature token with changeling." (CR 111.1, 702.73a).
fn make_shapeshifter(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &SHAPESHIFTER_2_2_BLUE, 1)?;
    Ok(())
}

/// "Creatures you control are every creature type. The same is true for creature spells you control and creature cards you
/// own that aren't on the battlefield." A static ability that works on objects in every zone (CR 611.3a), a type-changing
/// effect in layer 4 (CR 613.1d) that adds every creature type and keeps the types the object has (CR 205.3m). It is no
/// changeling and gives none: an effect that later sets a creature's type in layer 4 overrides it (the rulings), and what it
/// affected reverts once the Nexus leaves the battlefield, its tokens' changeling aside (the ruling). It applies before a replacement effect looks at a creature of
/// a type entering (the ruling: a Warrior's extra counter is on every creature that enters under your control).
pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}, {T}"), make_shapeshifter, "{3}, {T}: Create a 2/2 blue Shapeshifter creature token with changeling.")],
    statics: &[static_ability(
        Layer::Type,
        your_creatures_spells_and_cards,
        all_creature_types,
        "Creatures you control are every creature type. The same is true for creature spells you control and creature cards you own that aren't on the battlefield.",
    )
    .everywhere()],
    ..oracle::MASKWOOD_NEXUS
};

pub static EXTRA: &[&CardDef] = &[&SHAPESHIFTER_2_2_BLUE];
