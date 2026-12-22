use cantrip_api::*;
use cantrip_mechanics::triggers::THIS_ATTACKS;
use cantrip_mechanics::partner_with;
use cantrip_oracle as oracle;

/// "Attacking Warriors get +1/+1 until end of turn" (CR 508.3a, 611.2c): every attacking Warrior as the ability resolves, whoever
/// controls it, and none that attack later. The type is read through the Captain's words (CR 612.2).
fn pump_attacking_warriors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let warrior = g.words(item.object).subtype(Subtype::Warrior);
    let attackers: Vec<ObjectId> =
        g.state().battlefield().iter().copied().filter(|&id| g.is_attacking(id) && g.chars(id).has_subtype(warrior)).collect();
    instruction(g, |g| {
        for id in attackers {
            cantrip_mechanics::pump(g, item.object, id, 1, 1);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!("Blaring Recruiter", "Partner with Blaring Recruiter (When this creature enters, target player may put Blaring Recruiter into their hand from their library, then shuffle.)"),
        triggered(THIS_ATTACKS, pump_attacking_warriors, "Whenever this creature attacks, attacking Warriors get +1/+1 until end of turn."),
    ],
    ..oracle::BLARING_CAPTAIN
};
