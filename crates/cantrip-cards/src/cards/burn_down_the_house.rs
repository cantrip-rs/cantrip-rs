use cantrip_api::*;
use cantrip_mechanics::{effects, haste_until_end_of_turn, tokens};
use cantrip_oracle as oracle;

/// "Create three 1/1 red Devil creature tokens with "When this token dies, it deals 1 damage to any target." They gain haste
/// until end of turn." (CR 111.1, 702.10, 514.2): the three are created together, and haste is given to those made.
fn create_devils(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let made = tokens::create(g, item.controller, &tokens::DEVIL, 3)?;
    g.end_sentence();
    instruction(g, |g| {
        for devil in made {
            haste_until_end_of_turn(g, item.object, devil);
        }
    });
    Ok(())
}

/// "Burn Down the House deals 5 damage to each creature and each planeswalker." (CR 120.3): all at once.
fn burn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_creature_and_planeswalker(g, item, 5);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(burn, "Burn Down the House deals 5 damage to each creature and each planeswalker."),
    mode(create_devils, "Create three 1/1 red Devil creature tokens with \"When this token dies, it deals 1 damage to any target.\" They gain haste until end of turn."),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::BURN_DOWN_THE_HOUSE };

pub static EXTRA: &[&CardDef] = &[&tokens::DEVIL];
