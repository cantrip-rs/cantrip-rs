use cantrip_api::*;
use cantrip_mechanics::{lands, triggers};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of it, except the token isn't legendary." (CR 707.2, 707.9b, 111.1): the copiable values of the
/// Dragon that entered - what it is copying if it is a copy (CR 707.3), never its counters or other effects on it - as it last
/// existed if it has left the battlefield by now (CR 608.2h), with the one stated exception, for the ability's controller. The token
/// is a token, so its own entering triggers nothing here.
fn copy_it_nonlegendary(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(dragon) = item.subject else { return Ok(()) };
    let values = g.copiable_values(dragon).nonlegendary();
    g.create_token_copies_of(values, item.controller, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggers::ward::<2>("Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)"),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, triggers::another_nontoken_of_subtype_you_control_enters::<{ lands::sub(Subtype::Dragon) }>),
            copy_it_nonlegendary,
            "Whenever another nontoken Dragon you control enters, create a token that's a copy of it, except the token isn't legendary.",
        ),
    ],
    ..oracle::MIIRYM_SENTINEL_WYRM
};
