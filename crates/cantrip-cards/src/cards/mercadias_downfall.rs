use cantrip_api::*;
use cantrip_mechanics::{effects, nonbasic_lands_controlled, pump};
use cantrip_oracle as oracle;

/// "Each attacking creature gets +1/+0 until end of turn for each nonbasic land defending player controls." (CR 611.2a, 508.5): each
/// attacker's defending player is its own, and the lands are counted as this resolves (CR 608.2h). One instruction for all of them.
fn each_attacker_gets_per_nonbasic_land_of_its_defender(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        for creature in effects::creatures_on_the_battlefield(g) {
            if !g.is_attacking(creature) {
                continue;
            }
            let Some(defender) = g.defending_player(creature) else { continue };
            let lands = nonbasic_lands_controlled(g, defender) as i32;
            pump(g, item.object, creature, lands, 0);
        }
        Ok(())
    })
}

pub static CARD: CardDef = CardDef { spell: spell(&[], each_attacker_gets_per_nonbasic_land_of_its_defender), ..oracle::MERCADIAS_DOWNFALL };
