use cantrip_api::*;
use cantrip_mechanics::combat::create_attacking_of_your_choice;
use cantrip_mechanics::delayed;
use cantrip_mechanics::tokens::WHITE_FLYING_ANGEL;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_oracle as oracle;

/// "Whenever Geist of Saint Traft attacks, create a 4/4 white Angel creature token with flying that's tapped and attacking. Exile that
/// token at end of combat." (CR 508.4, 603.7). The token is never declared as an attacker, and the delayed ability at end of combat is
/// about the token made (CR 400.7).
fn create_an_attacking_angel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let angel = g.card_id(&WHITE_FLYING_ANGEL);
    let made = create_attacking_of_your_choice(g, item.controller, item.object, angel, 1, true)?;
    delayed::at_end_of_combat_about(g, item, 0, &made);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        create_an_attacking_angel,
        "Whenever Geist of Saint Traft attacks, create a 4/4 white Angel creature token with flying that's tapped and attacking. Exile that token at end of combat.",
    )],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile that token at end of combat.")],
    ..oracle::GEIST_OF_SAINT_TRAFT
};

pub static EXTRA: &[&CardDef] = &[&WHITE_FLYING_ANGEL];
