use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::{choose, effects, select};
use cantrip_oracle as oracle;

/// "Whenever this creature attacks, you may tap another untapped Citizen you control. If you do, this creature gets +1/+0 and gains
/// lifelink until end of turn." (CR 603.5, 701.26a): a summoning-sick Citizen may be tapped; with no other untapped Citizen nothing is
/// asked; "if you do" holds only when a Citizen was really chosen and tapped. Not a target.
fn may_tap_citizen_for_lifelink(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let citizen_word = g.words(item.object).subtype(Subtype::Citizen);
    let others: Vec<ObjectId> = g
        .permanents_of(you)
        .into_iter()
        .filter(|&id| id != item.object && !g.obj(id).tapped && g.chars(id).has_subtype(citizen_word))
        .collect();
    if others.is_empty() {
        return Ok(());
    }
    if let Some(&citizen) = choose::select(g, you, item.object, Purpose::Tap, others, select::cards(select::up_to(1)).called("Citizen"))?.first() {
        g.tap(citizen);
        effects::this_gets_and_gains_lifelink::<1, 0>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        THIS_ATTACKS,
        may_tap_citizen_for_lifelink,
        "Whenever this creature attacks, you may tap another untapped Citizen you control. If you do, this creature gets +1/+0 and gains lifelink until end of turn.",
    )],
    ..oracle::CIVIL_SERVANT
};
