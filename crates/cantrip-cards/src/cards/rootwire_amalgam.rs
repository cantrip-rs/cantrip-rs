use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens};
use cantrip_oracle as oracle;

/// "Create an X/X colorless Golem artifact creature token, where X is three times this creature's power. It gains haste until end of
/// turn." The power is the one it had as the ability resolves, or as it last was once sacrificed (CR 608.2h, 113.7a). X sets
/// the token's power and toughness, so a negative one is kept, not raised to 0 (CR 107.1b's exception, 111.3; owner's ruling, #3716).
fn make_golem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let x = 3 * targets::power_or_last_known(g, item.object);
    let made = tokens::create_sized(g, item.object, item.controller, &tokens::GOLEM, (x, x), 1)?;
    // "It gains haste" is one instruction for every token made, so the loop is one instruction of the card's text.
    instruction(g, |g| {
        for token in made {
            effects::gain_until_end_of_turn(g, item.object, token, Keyword::Haste);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{3}{G}{G}").and(SACRIFICE_THIS), make_golem, "{3}{G}{G}, Sacrifice this creature: Create an X/X colorless Golem artifact creature token, where X is three times this creature's power. It gains haste until end of turn. Activate only as a sorcery.").sorcery_speed()],
    ..oracle::ROOTWIRE_AMALGAM
};

pub static EXTRA: &[&CardDef] = &[&tokens::GOLEM];
