use cantrip_api::*;
use cantrip_mechanics::{effects::ask_may, targets, triggers};
use cantrip_oracle as oracle;

const ROLL_AGAIN: Question = Question::new("DelinaRollAgain", "roll again?", "Each roll makes another token", "Roll again", "Don't");

/// "At end of combat, exile this token."
fn exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if g.is_on_battlefield(item.object) {
        g.exile(item.object);
    }
    Ok(())
}

/// The ability each token copy has by the copy's exception (CR 707.9a). Not a card anyone plays: a definition for the exception's
/// ability to be referred to by. It is one of the token's copiable values, so a copy of the token has it too.
pub static EXCEPTION: CardDef = CardDef {
    name: "Delina, Wild Mage (copy exception)",
    abilities: &[triggered(triggers::END_OF_COMBAT, exile_this, "At end of combat, exile this token.")],
    ..CardDef::BLANK
};

/// "Then roll a d20. 1—14 | Create a tapped and attacking token that's a copy of that creature, except it's not legendary and it has
/// 'At end of combat, exile this token.' 15—20 | Create one of those tokens. You may roll again." (CR 706.3, 706.3c, 707.9, 508.4):
/// each roll made again reads the same table, and what a token attacks is its controller's choice as it enters.
fn roll_for_tokens(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let exception = AbilityRef { card: g.card_id(&EXCEPTION), index: 0 };
    loop {
        let result = g.roll_die(item.controller, 20).result;
        if (1..=20).contains(&result) {
            let values = g.copiable_values(creature).nonlegendary().with_ability(exception);
            g.create_token_copies_attacking(values, item.controller, 1, true, None)?;
        }
        if !(15..=20).contains(&result) || !ask_may(g, item.controller, item.object, Purpose::Ask(&ROLL_AGAIN))? {
            return Ok(());
        }
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ATTACKS,
        roll_for_tokens,
        "Whenever Delina attacks, choose target creature you control, then roll a d20.\n1\u{2014}14 | Create a tapped and attacking token that's a copy of that creature, except it's not legendary and it has \"At end of combat, exile this token.\"\n15\u{2014}20 | Create one of those tokens. You may roll again.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    ..oracle::DELINA_WILD_MAGE
};

pub static EXTRA: &[&CardDef] = &[&EXCEPTION];
