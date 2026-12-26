use cantrip_api::*;
use cantrip_mechanics::{chosen_type, effects, players};
use cantrip_oracle as oracle;

/// "Each player chooses a creature type. Destroy all creatures that aren't of a type chosen this way. They can't be regenerated"
/// (CR 608.2d, 701.19c): each player in turn order, from the active player on, chooses a type knowing the types chosen before
/// (CR 101.4); a creature of any chosen type survives. The creatures are judged after all the choices and destroyed together.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let everyone: Vec<PlayerId> = g.state().apnap().collect();
    let mut chosen: Vec<Subtype> = Vec::new();
    players::each_in_turn(g, &everyone, |g, player| {
        chosen.push(chosen_type::creature_type_now(g, player, item.object)?);
        Ok(())
    })?;
    let doomed: Vec<ObjectId> = effects::creatures_on_the_battlefield(g)
        .into_iter()
        .filter(|&id| !chosen.iter().any(|&t| g.chars(id).has_subtype(t)))
        .collect();
    g.destroy_all_no_regen(&doomed);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    ..oracle::HARSH_MERCY
};
