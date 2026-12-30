use cantrip_api::*;
use cantrip_mechanics::{effects, prevention};
use cantrip_oracle as oracle;

/// "Prevent the next X damage that would be dealt to you this turn. Draw a card." (CR 615.7, 121.1): a shield of X on the spell's
/// controller, then the draw. X is the one announced as the spell is cast.
fn prevent_x_to_you_and_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    prevention::this_turn(g, item, Target::Player(item.controller), 0, Shield::Next(item.x));
    effects::draw(g, item, 1)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], prevent_x_to_you_and_draw),
    granted_preventions: &[prevention::ANY_DAMAGE.text("Prevent the next X damage that would be dealt to you this turn.")],
    ..oracle::FESTIVAL_OF_THE_GUILDPACT
};
