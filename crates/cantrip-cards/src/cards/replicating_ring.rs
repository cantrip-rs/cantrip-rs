use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// The colorless snow artifact token named Replicated Ring (CR 111.4, 205.4g).
pub static REPLICATED_RING: CardDef = CardDef {
    name: "Replicated Ring",
    has_cost: false,
    types: TypeSet::of(&[CardType::Artifact]),
    supertypes: Supertypes { basic: false, legendary: false, snow: true, world: false },
    abilities: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    text: "{T}: Add one mana of any color.",
    ..CardDef::BLANK
};

/// "Put a night counter on this artifact. Then if it has eight or more night counters on it, remove all of them and create eight
/// [Replicated Rings]" (CR 122.1, 608.2c): the count is looked at only here (its ruling), and a Ring that has left has no
/// counters to remove and makes none.
fn nightfall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let ring = item.object;
    g.add_counters(ring, CounterKind::Night, 1);
    let nights = g.obj(ring).counters(CounterKind::Night);
    if g.is_on_battlefield(ring) && nights >= 8 {
        g.remove_counters(ring, CounterKind::Night, nights);
        tokens::create(g, item.controller, &REPLICATED_RING, 8)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
        triggered(
            triggers::YOUR_UPKEEP,
            nightfall,
            "At the beginning of your upkeep, put a night counter on this artifact. Then if it has eight or more night counters on it, remove all of them and create eight colorless snow artifact tokens named Replicated Ring with \"{T}: Add one mana of any color.\"",
        ),
    ],
    ..oracle::REPLICATING_RING
};

pub static EXTRA: &[&CardDef] = &[&REPLICATED_RING];
