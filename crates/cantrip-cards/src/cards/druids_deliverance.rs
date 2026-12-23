use cantrip_api::*;
use cantrip_mechanics::{populate, prevention};
use cantrip_oracle as oracle;

/// "Prevent all combat damage that would be dealt to you this turn. Populate. (Create a token that's a copy of a creature token
/// you control.)" (CR 615.1, 611.2, 701.36a): the prevention of combat damage dealt to the spell's controller until end of turn,
/// then the populate, which is its own sentence. The populate asks for the token it copies only as the spell resolves.
fn prevent_combat_damage_to_you_then_populate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::Player(item.controller), 0, Shield::All);
    populate::populate(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_combat_damage_to_you_then_populate),
    granted_preventions: &[prevention::COMBAT_DAMAGE.text("Prevent all combat damage that would be dealt to you this turn.")],
    ..oracle::DRUIDS_DELIVERANCE
};
