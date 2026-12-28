use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "Havi has indestructible as long as there are four or more historic cards in your graveyard" (CR 604.1, 700.6, 613.1f):
/// only Havi, each card judged as the layers make it.
fn itself_with_four_historic_cards_in_your_graveyard(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    let state = q.state();
    affected == source && state.graveyard_cards(state.obj(source).controller).filter(|&card| triggers::is_historic_chars(&q.chars(card))).count() >= 4
}

/// "Whenever Havi or another legendary creature you control dies" (CR 700.4, 700.7, 603.10a), about it, for its mana value
/// as it last was on the battlefield (the ruling).
fn havi_or_another_legendary_creature_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::ThisOrAnother, event, |q, old| {
        let chars = q.chars(old);
        chars.is(CardType::Creature) && chars.supertypes.legendary
    })?;
    if q.controller(old) == me.controller { Fired::about(Target::Object(old)) } else { None }
}

/// "Target legendary creature card with lesser mana value from your graveyard" (CR 115.1, 202.3, 608.2h).
fn legendary_creature_card_with_lesser_mana_value(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::card_in_your_graveyard(q, asker, t, &[CardType::Creature])
        && matches!((t, q.event_subject()), (Target::Object(card), Target::Object(died))
            if q.chars(card).supertypes.legendary && q.mana_value(card) < q.mana_value(died))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_with_four_historic_cards_in_your_graveyard,
        statics::have_indestructible,
        "Havi has indestructible as long as there are four or more historic cards in your graveyard.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, havi_or_another_legendary_creature_you_control_dies),
        effects::return_first_target_to_battlefield_tapped,
        "Sage Project \u{2014} Whenever Havi or another legendary creature you control dies, return target legendary creature card with lesser mana value from your graveyard to the battlefield tapped.",
    )
    .targets(&[target(legendary_creature_card_with_lesser_mana_value)])],
    ..oracle::HAVI_THE_ALL_FATHER
};
