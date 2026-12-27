use cantrip_api::*;
use cantrip_mechanics::{copy, effects, targets, triggers};
use cantrip_oracle as oracle;

/// "If you don't control a planeswalker" (CR 603.4): an intervening "if", judged when the end step begins and again as the
/// ability resolves, on the planeswalkers its controller controls now.
fn you_dont_control_a_planeswalker(q: &dyn Query, asker: &Asker) -> bool {
    !q.permanents_of(asker.controller).into_iter().any(|id| q.chars(id).is(CardType::Planeswalker))
}

/// The ability each token copy has by the copy's exception (CR 707.9a). Not a card anyone plays: a definition for the
/// exception's ability to be referred to by. It is part of the copy's copiable values (CR 707.9a), so a copy of a token
/// Face Yourself made has it too.
pub static EXCEPTION: CardDef = CardDef {
    name: "Face Yourself (copy exception)",
    abilities: &[triggered(
        triggers::EACH_END_STEP,
        effects::sacrifice_self,
        "At the beginning of the end step, if you don't control a planeswalker, sacrifice this creature.",
    )
    .condition(you_dont_control_a_planeswalker)],
    ..CardDef::BLANK
};

/// "Except it has haste and [the exception's ability]" (CR 707.9a): both are part of each token's copiable values.
fn copy_each_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exception = AbilityRef { card: g.card_id(&EXCEPTION), index: 0 };
    copy::copy_each_creature_target_player_controls(g, item, |values| values.with_keyword(Keyword::Haste).with_ability(exception))
}

pub static CARD: CardDef = CardDef { spell: spell(&[targets::PLAYER], copy_each_creature), ..oracle::FACE_YOURSELF };

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
