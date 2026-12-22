use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets};
use cantrip_oracle as oracle;

/// "A creature named Festering Newt" (CR 201.2a, 701.21a).
fn creature_named_festering_newt(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    targets::filters::creature(q, asker, id) && library::object_names(q, id).contains(&"Festering Newt")
}

/// "Each opponent loses 4 life. You gain life equal to the life lost this way."
fn drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::each_opponent_loses_life_you_gain_life_lost(g, item.controller, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{1}, {T}").and(sacrifice(1, targets::filters::creature)), effects::gain_life_amount::<4>, "{1}, {T}, Sacrifice a creature: You gain 4 life."),
        ability(
            cost("{1}, {T}").and(sacrifice(1, creature_named_festering_newt)),
            drain,
            "{1}, {T}, Sacrifice a creature named Festering Newt: Each opponent loses 4 life. You gain life equal to the life lost this way.",
        ),
    ],
    ..oracle::BUBBLING_CAULDRON
};
