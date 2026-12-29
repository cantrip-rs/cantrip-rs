use cantrip_api::*;
use cantrip_mechanics::library::{look_at_top, Rest};
use cantrip_mechanics::{ninjutsu, statics, triggers};
use cantrip_oracle as oracle;

/// "Whenever you activate a ninjutsu ability" (CR 603.2, 702.49a), commander ninjutsu among them (CR 702.49d).
fn you_activate_a_ninjutsu_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let (_, player, def) = triggers::activation(q, event)?;
    if player == me.controller && def.ninjutsu { Fired::PLAIN } else { None }
}

/// "Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in
/// any order."
fn look_at_three(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    look_at_top(g, item.controller, item.object, 3, (1, 1), false, |_| true, Rest::BottomChosen)?;
    Ok(())
}

/// "Each creature card in your hand" (CR 613.1f, 702.49a).
fn creature_card_in_your_hand(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    q.state().obj(affected).zone == Zone::hand(q.controller(source)) && so_far.is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ABILITY_ACTIVATED, you_activate_a_ninjutsu_ability),
        look_at_three,
        "Whenever you activate a ninjutsu ability, look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order. This ability triggers only once each turn.",
    )
    .triggers_each_turn(1)],
    delayed: &[ninjutsu::ninjutsu(mana("{2}{U}{B}"), "Ninjutsu {2}{U}{B}")],
    statics: &[static_ability(Layer::Ability, creature_card_in_your_hand, statics::grant_delayed_ability, "Each creature card in your hand has ninjutsu {2}{U}{B}.")
        .everywhere()],
    ..oracle::SATORU_UMEZAWA
};
