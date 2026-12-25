use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("CopySpell", "copy that spell?", "You may choose new targets for the copy", "Copy it", "Don't copy").no_default();

/// "Whenever you copy a spell" (CR 707.10, 603.2): once for each copy put onto the stack, about the spell that was copied. A card
/// copied anywhere else, to be cast, is no spell, and no `Copied` tells of it.
fn you_copy_a_spell(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match *event {
        Event::Copied { original, player, .. } if player == me.controller => Fired::about(Target::Object(original)),
        _ => None,
    }
}

/// "Up to one target opponent may also copy that spell. They may choose new targets for that copy." (CR 707.10): that opponent controls
/// the copy, so it is no copy of yours.
fn target_opponent_may_copy_it(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(opponent), Some(spell)) = (targets::player(g, item, 0), item.subject.object()) else { return Ok(()) };
    if effects::ask_may(g, opponent, item.object, Purpose::Ask(&ASK))? {
        g.copy_spell(spell, opponent, true)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when(EventMask::BECAME_TARGET, triggers::you_or_your_permanent_targeted_by_an_opponent),
            triggers::counter_that_spell_or_ability_unless_that_player_pays_life::<4>,
            "Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless that player pays 4 life.",
        ),
        triggered(
            when_asked(EventMask::COPIED, you_copy_a_spell),
            target_opponent_may_copy_it,
            "Whenever you copy a spell, up to one target opponent may also copy that spell. They may choose new targets for that copy.",
        )
        .targets(&[targets::OPPONENT.between(0, 1)]),
    ],
    ..oracle::PARNESSE_THE_SUBTLE_BRUSH
};
