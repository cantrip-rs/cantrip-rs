use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_mechanics::{populate, tokens, triggers};
use cantrip_oracle as oracle;

/// "When Ghired enters, create a 4/4 green Rhino creature token with trample." (CR 603.6a, 111.1).
fn create_a_rhino(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::RHINO, 1)?;
    Ok(())
}

/// "Whenever Ghired attacks, populate. The token enters tapped and attacking." (CR 701.36a, 508.4): its controller chooses which player,
/// planeswalker or battle the copy attacks as it enters, whatever Ghired attacks. It was not declared as an attacker, and a copy that is
/// no creature only enters tapped (CR 506.3, the ruling).
fn populate_tapped_and_attacking(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(token) = populate::choose_creature_token(g, item)? else { return Ok(()) };
    let values = g.copiable_values(token);
    g.create_token_copies_attacking(values, item.controller, 1, true, None)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, create_a_rhino, "When Ghired enters, create a 4/4 green Rhino creature token with trample."),
        triggered(
            when(EventMask::ATTACKS, triggers::this_attacks),
            populate_tapped_and_attacking,
            "Whenever Ghired attacks, populate. The token enters tapped and attacking.",
        ),
    ],
    ..oracle::GHIRED_CONCLAVE_EXILE
};

pub static EXTRA: &[&CardDef] = &[&tokens::RHINO];
