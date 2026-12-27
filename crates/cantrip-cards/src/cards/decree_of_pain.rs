use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Destroy all creatures. They can't be regenerated. Draw a card for each creature destroyed this way." (CR 701.8a, 701.19c,
/// 608.2h): all go at once; only those that were destroyed count, not an indestructible one nor one a shield counter or
/// another replacement saved.
fn destroy_then_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let destroyed = g.destroy_all_no_regen(&creatures).count();
    effects::draw(g, item, destroyed)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], destroy_then_draw),
    abilities: &[
        triggers::cycling(mana("{3}{B}{B}"), "Cycling {3}{B}{B} ({3}{B}{B}, Discard this card: Draw a card.)"),
        triggered(
            triggers::YOU_CYCLE_THIS_CARD,
            effects::all_creatures_get::<-2, -2>,
            "When you cycle this card, all creatures get -2/-2 until end of turn.",
        ),
    ],
    ..oracle::DECREE_OF_PAIN
};
