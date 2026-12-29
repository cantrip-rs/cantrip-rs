use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets, triggers};
use cantrip_oracle as oracle;

const EXILE_THIS: Question = Question::new(
    "ExileThis",
    "exile {subject} from your graveyard?",
    "When you do, return each nonland permanent you don't control to its owner's hand",
    "Exile it",
    "Don't exile it",
);

/// "Whenever you cast a colorless spell with mana value 7 or greater" (CR 603.2, 105.2c, 202.3e).
fn you_cast_a_big_colorless_spell(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::colorless_spell_you_cast_about(q, me, event)
        .filter(|f| matches!(f.subject, Target::Object(spell) if q.mana_value(spell) >= 7))
}

/// "You may exile this card from your graveyard. When you do, ..." (CR 603.12, 400.7): asked while the card is still there; the return is
/// a reflexive ability of its own, which can be responded to.
fn may_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if effects::ask_may_this_card(g, item, Purpose::Ask(&EXILE_THIS))? {
        g.exile(item.object);
        let this = g.card_id(&CARD);
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(this, 0), Target::None);
    }
    Ok(())
}

/// "Return each nonland permanent you don't control to its owner's hand" (CR 400.3, 608.2h): all at once, tokens too.
fn return_each_nonland_permanent_you_dont_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let mut permanents = g.state().battlefield().to_vec();
    permanents.retain(|&p| g.controller(p) != item.controller && !g.chars(p).is(CardType::Land));
    g.return_to_hand(&permanents);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: spell(&[targets::NONLAND_PERMANENT_YOU_DONT_CONTROL], effects::return_first_target_to_hand),
    abilities: &[triggered(
        when_asked(EventMask::SPELL_CAST, you_cast_a_big_colorless_spell),
        may_exile_this,
        "Whenever you cast a colorless spell with mana value 7 or greater, you may exile this card from your graveyard. When you do, return each nonland permanent you don't control to its owner's hand.",
    )
    // It exiles this card from the graveyard, so it functions only there (CR 113.6m).
    .functions_in(IN_A_GRAVEYARD)],
    delayed: &[delayed_trigger(
        return_each_nonland_permanent_you_dont_control,
        "When you do, return each nonland permanent you don't control to its owner's hand.",
    )],
    ..oracle::UGINS_BINDING
};
