use cantrip_api::*;
use cantrip_mechanics::{effects, land_cards_in_graveyard, select, tokens, triggers};
use cantrip_oracle as oracle;

/// "This spell costs {1} less to cast for each land card in your graveyard" (CR 601.2f, 118.7a): counted as the cost is determined.
fn less_for_each_land_card_in_your_graveyard(q: &dyn Query, _: ObjectId, player: PlayerId, _: Costed, _: &[Target]) -> CostDelta {
    CostDelta::less(land_cards_in_graveyard(q, player) as u32)
}

/// "You may sacrifice a land. If you do, draw a card." (CR 701.21a, 608.2c-d): the draw follows only a sacrifice that happened.
fn may_sacrifice_a_land_to_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::may_sacrifice(g, item.controller, item.object, select::LAND_CARD)?.is_empty() {
        return Ok(());
    }
    effects::draw_a_card(g, item)
}

/// "Whenever a Desert card is put into your graveyard from anywhere" (CR 603.2c): each such card is an event of its own, a Desert as it is
/// in the graveyard, the word read through Yuma's text (CR 612.2).
fn a_desert_card_is_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::a_card_is_put_into_your_graveyard(q, me, event)
        .filter(|fired| fired.subject.object().is_some_and(|card| q.chars(card).has_subtype(q.words(me.source).subtype(Subtype::Desert))))
}

/// "Create a 4/2 green Plant Warrior creature token with reach" (CR 111.1).
fn create_a_plant_warrior(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::PLANT_WARRIOR, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    own_cost_changes: &[less_for_each_land_card_in_your_graveyard],
    abilities: &[
        triggered(triggers::THIS_ENTERS_OR_ATTACKS, may_sacrifice_a_land_to_draw, "Whenever Yuma enters or attacks, you may sacrifice a land. If you do, draw a card."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_desert_card_is_put_into_your_graveyard),
            create_a_plant_warrior,
            "Whenever a Desert card is put into your graveyard from anywhere, create a 4/2 green Plant Warrior creature token with reach.",
        ),
    ],
    ..oracle::YUMA_PROUD_PROTECTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::PLANT_WARRIOR];
