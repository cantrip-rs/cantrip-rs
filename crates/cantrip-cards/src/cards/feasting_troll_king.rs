use cantrip_api::*;
use cantrip_mechanics::{effects, history, targets::filters, tokens, triggers, your_turn};
use cantrip_oracle as oracle;

/// "Create three Food tokens" (CR 111.10b), made at once.
fn create_three_foods(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::FOOD, 3)?;
    Ok(())
}

/// Vigilance and trample are core keywords.
pub static CARD: CardDef = CardDef {
    abilities: &[
        // "When this creature enters, if you cast it from your hand, ..." (CR 603.4).
        triggered(triggers::THIS_ENTERS, create_three_foods, "When this creature enters, if you cast it from your hand, create three Food tokens.")
            .condition(history::if_you_cast_it_from_your_hand),
        ability(
            sacrifice(3, filters::food),
            effects::return_this_card_to_battlefield,
            "Sacrifice three Foods: Return this card from your graveyard to the battlefield. Activate only during your turn.",
        )
        .condition(your_turn)
        .from(ZoneKind::Graveyard),
    ],
    ..oracle::FEASTING_TROLL_KING
};

pub static EXTRA: &[&CardDef] = &[&tokens::FOOD];
