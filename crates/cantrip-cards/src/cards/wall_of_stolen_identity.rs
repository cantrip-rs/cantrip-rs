use cantrip_api::*;
use cantrip_mechanics::{copy, effects};
use cantrip_oracle as oracle;

/// "You may have this creature enter as a copy of any creature on the battlefield, except it's a Wall in addition to its other types and has
/// defender" (CR 614.1c, 707.2, 707.9a-b): a choice, not a target (CR 608.2d). "When you do" is a linked trigger (CR 603.11, 607.2) that is no
/// part of the copy, and doesn't happen if another copy effect is applied after this one (CR 707.9g).
fn enter_as_copy(g: &mut dyn Game, entry: &mut Entering) -> Result<(), Suspend> {
    let entering = entry.object;
    let candidates = copy::others_on_the_battlefield(g, entry, |c| c.is(CardType::Creature));
    let exception = |q: &dyn Query, copy: Copiable| copy.with_subtype(q.words(entering).subtype(Subtype::Wall)).with_keyword(Keyword::Defender);
    let when_you_do = CopyAlso { when_you_do: Some(AbilityRef::delayed(g.card_id(&CARD), 0)), ..CopyAlso::NONE };
    copy::enter_as_copy_and(g, entry, &candidates, exception, when_you_do, &copy::COPY_AS_ENTERS).map(|_| ())
}

/// The copied creature is tapped if it is still there (CR 400.7), whatever it has become; it stays tapped only while you control this one.
fn hold_the_copied_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if let Target::Object(copied) = item.subject
        && is_live(g, copied)
        && g.is_on_battlefield(copied)
    {
        effects::tap_while_you_control_source(g, item, copied);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters_as_copy: Some(enter_as_copy),
    delayed: &[delayed_trigger(
        hold_the_copied_creature,
        "When you do, tap the copied creature and it doesn't untap during its controller's untap step for as long as you control this creature.",
    )],
    ..oracle::WALL_OF_STOLEN_IDENTITY
};
