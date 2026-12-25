use cantrip_api::*;
use cantrip_mechanics::{copy, triggers::{if_you_cast_it, THIS_ENTERS}};
use cantrip_oracle as oracle;

/// "When this creature enters, if you cast it, create two tokens that are copies of it." (CR 603.4, 111.1, 707.2). A token copy
/// entering is not cast, so it makes no more copies. A prototyped cast makes prototyped copies (CR 719.3c, 719.3d).
fn create_two_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    copy::create_token_copies_of_it(g, item, 2, |_, values| values)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(THIS_ENTERS, create_two_copies, "When this creature enters, if you cast it, create two tokens that are copies of it.")
            .condition(if_you_cast_it),
    ],
    ..oracle::SKITTERBEAM_BATTALION
};
