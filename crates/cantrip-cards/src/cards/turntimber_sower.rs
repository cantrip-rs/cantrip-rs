use cantrip_api::*;
use cantrip_mechanics::{effects, targets, targets::filters, tokens, triggers};
use cantrip_oracle as oracle;

fn create_a_plant(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PLANT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // CR 603.2c: the land cards put there together trigger it once.
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::land_cards_put_into_your_graveyard),
            create_a_plant,
            "Whenever one or more land cards are put into your graveyard from anywhere, create a 0/1 green Plant creature token.",
        )
        .once_per_batch(),
        ability(
            cost("{G}").and(sacrifice(3, filters::creature)),
            effects::return_first_target_to_hand,
            "{G}, Sacrifice three creatures: Return target land card from your graveyard to your hand.",
        )
        .targets(&[targets::LAND_CARD_IN_YOUR_GRAVEYARD]),
    ],
    ..oracle::TURNTIMBER_SOWER
};

pub static EXTRA: &[&CardDef] = &[&tokens::PLANT];
