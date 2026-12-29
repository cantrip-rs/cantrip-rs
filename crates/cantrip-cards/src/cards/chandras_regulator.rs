use cantrip_api::*;
use cantrip_mechanics::{copy, effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever you activate a loyalty ability of a Chandra planeswalker" (CR 606.2, 603.2): as Keral Keep Disciples reads it, but about the
/// ability on the stack, to copy it.
fn you_activate_chandra_loyalty_ability(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let chars = q.chars(triggers::loyalty_ability_you_activated(q, me, event)?);
    if !chars.is(CardType::Planeswalker) || !chars.has_subtype(Subtype::Chandra) {
        return None;
    }
    Fired::about(triggers::activated_ability_on_stack(q, event)?)
}

/// "You may pay {1}. If you do, copy that ability. You may choose new targets for the copy." (CR 118.12, 707.10c)
fn may_pay_to_copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::may_pay_to_copy_the_activated_ability(g, item, cost("{1}"))
}

/// "A Mountain card or a red card" (CR 205.3i, 105.2): both words of this artifact's text (CR 612.2).
fn mountain_or_red_card(q: &dyn Query, asker: &Asker, card: ObjectId) -> bool {
    let (words, chars) = (q.words(asker.source), q.chars(card));
    chars.has_subtype(words.subtype(Subtype::Mountain)) || chars.colors.has(words.color(Color::Red))
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ABILITY_ACTIVATED, you_activate_chandra_loyalty_ability),
            may_pay_to_copy_it,
            "Whenever you activate a loyalty ability of a Chandra planeswalker, you may pay {1}. If you do, copy that ability. You may choose new targets for the copy.",
        ),
        ability(
            cost("{1}, {T}").and(discard(1, mountain_or_red_card)),
            |g, item| effects::draw(g, item, 1),
            "{1}, {T}, Discard a Mountain card or a red card: Draw a card.",
        ),
    ],
    ..oracle::CHANDRAS_REGULATOR
};
