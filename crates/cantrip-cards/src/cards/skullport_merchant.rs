use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::tokens::{self, TREASURE};
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "Sacrifice another creature or a Treasure" (CR 701.21a, 111.10a): a sacrifice cost that takes another creature or a Treasure
/// you control. Skullport Merchant prints it.
fn another_creature_or_treasure(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    filters::another_creature(q, asker, id) || filters::treasure(q, asker, id)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_a_treasure,
            "When this creature enters, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")",
        ),
        ability(
            cost("{1}{B}").and(sacrifice(1, another_creature_or_treasure)),
            effects::draw_a_card,
            "{1}{B}, Sacrifice another creature or a Treasure: Draw a card.",
        ),
    ],
    ..oracle::SKULLPORT_MERCHANT
};

pub static EXTRA: &[&CardDef] = &[&TREASURE];
