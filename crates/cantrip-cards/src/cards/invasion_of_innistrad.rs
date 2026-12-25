use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Exile target card from a graveyard. If it was a creature card, create a 2/2 black Zombie creature token." (CR 608.2c): the
/// creature check reads the card as the ability resolves, before it is exiled; a card gone by then is neither exiled nor
/// replaced by a token (CR 608.2b).
fn exile_card_then_zombie_if_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let creature = g.chars(card).is(CardType::Creature);
    effects::exile_first_target(g, item)?;
    g.end_sentence();
    if creature {
        tokens::create_zombies::<1>(g, item)?;
    }
    Ok(())
}

/// Deluge of the Dead: "When this enchantment enters, create two 2/2 black Zombie creature tokens." and "{2}{B}: Exile target
/// card from a graveyard. If it was a creature card, create a 2/2 black Zombie creature token." (CR 603.6a, 602.1)
pub static BACK: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            tokens::create_zombies::<2>,
            "When this enchantment enters, create two 2/2 black Zombie creature tokens.",
        ),
        ability(
            cost("{2}{B}"),
            exile_card_then_zombie_if_creature,
            "{2}{B}: Exile target card from a graveyard. If it was a creature card, create a 2/2 black Zombie creature token.",
        )
        .targets(&[targets::CARD_IN_A_GRAVEYARD]),
    ],
    ..oracle::DELUGE_OF_THE_DEAD
};

/// "When this Siege enters, target creature an opponent controls gets -13/-13 until end of turn." (CR 613.4c)
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        effects::target_creature_gets::<-13, -13>,
        "When this Siege enters, target creature an opponent controls gets -13/-13 until end of turn.",
    )
    .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS])],
    back: Some(&BACK),
    ..oracle::INVASION_OF_INNISTRAD
};
