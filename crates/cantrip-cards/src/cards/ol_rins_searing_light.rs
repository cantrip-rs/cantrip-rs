use cantrip_api::*;
use cantrip_mechanics::{greatest_power, spell_mastery};
use cantrip_oracle as oracle;

/// "Each opponent exiles a creature with the greatest power among creatures that player controls. Spell mastery - If there are two
/// or more instant and/or sorcery cards in your graveyard, Olorin's Searing Light deals damage to each opponent equal to the power
/// of the creature they exiled." (CR 101.4, 207.2c, 608.2h): each opponent, in turn order from the active player, picks among
/// their ties, and all are exiled together. Spell mastery is judged then (the spell is still on the stack), and the
/// power is what each creature had as it last existed; the damage is one event, and an opponent who exiled nothing takes none.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let opponents: Vec<PlayerId> = g.state().apnap().filter(|&p| p != item.controller).collect();
    let picks = greatest_power::each_picks_one_with_the_greatest_power(g, item.object, &opponents, Purpose::Exile)?;
    let doomed: Vec<ObjectId> = picks.iter().map(|&(_, creature)| creature).collect();
    g.exile_all(&doomed);
    g.end_sentence();
    if spell_mastery(g, item.controller) {
        let hits: Vec<(ObjectId, Target, u32)> = picks
            .iter()
            .filter(|&&(_, creature)| !g.is_on_battlefield(creature))
            .map(|&(opponent, creature)| (item.object, Target::Player(opponent), g.chars(creature).power.unwrap_or(0).max(0) as u32))
            .collect();
        g.damage_together(&hits);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], effect), ..oracle::OL_RINS_SEARING_LIGHT };
