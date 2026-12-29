use cantrip_api::*;
use cantrip_mechanics::{replacements, triggers};
use cantrip_oracle as oracle;

const PAY_LIFE_TO_TAKE_IT: Question = Question::new(
    "PayLifeToTakeIt",
    "pay life equal to that card's mana value to put it onto the battlefield under your control?",
    "",
    "Pay life",
    "Decline",
);

/// "It's a Warlock in addition to its other types" (CR 205.1b, 611.2e): what the card enters as, for as long as it is that object
/// (CR 611.2a, 400.7). The subtype is read through the words of the ability (CR 612.1).
static AS_A_WARLOCK: EntersAs = EntersAs { subtypes: &[Subtype::Warlock], ..EntersAs::NONE };

/// "Whenever a creature card is put into an opponent's graveyard from anywhere, you may pay life equal to its mana value. If you do,
/// put it onto the battlefield under your control. It's a Warlock in addition to its other types." (CR 603.2c, 118.12, 110.2a): the
/// card is the trigger's subject. The life may be paid even if the card has left the graveyard; then nothing is put (CR 400.7).
fn may_pay_life_to_take_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(card) = item.subject else { return Ok(()) };
    let cost = Cost::pay_life(g.mana_value(card));
    if g.may_pay(g.item_asker(item, item.controller), item.object, cost, &PAY_LIFE_TO_TAKE_IT)? {
        g.put_onto_battlefield_as(card, item.controller, item, &AS_A_WARLOCK)?;
    }
    Ok(())
}

/// "If a Warlock you control would die" (CR 614.1a, 700.4): a Warlock controlled by this effect's controller and put into a
/// graveyard from the battlefield, a creature or not.
fn warlock_you_control_would_die(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.from.is(ZoneKind::Battlefield)
            && z.to.is(ZoneKind::Graveyard)
            && q.controller(z.object) == asker.controller
            && q.chars(z.object).has_subtype(q.words(asker.source).subtype(Subtype::Warlock)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::CREATURE_CARD_PUT_INTO_AN_OPPONENTS_GRAVEYARD,
        may_pay_life_to_take_it,
        "Whenever a creature card is put into an opponent's graveyard from anywhere, you may pay life equal to its mana value. If you do, put it onto the battlefield under your control. It's a Warlock in addition to its other types.",
    )],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        warlock_you_control_would_die,
        replacements::exile_instead_apply,
        "exiled instead of dying",
    )],
    ..oracle::LORCAN_WARLOCK_COLLECTOR
};
