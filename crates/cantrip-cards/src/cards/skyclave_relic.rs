use cantrip_api::*;
use cantrip_mechanics::kicker::was_kicked;
use cantrip_mechanics::triggers::THIS_ENTERS;
use cantrip_oracle as oracle;

/// "Create two tapped tokens that are copies of this artifact" (CR 707.2, 110.5b): both at once, of this artifact as it is, or as it last
/// was if it has left the battlefield (CR 608.2h). They were not cast, so they were not kicked and make no more.
fn two_tapped_copies(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let values = g.copiable_values(item.object);
    g.create_token_copies_tapped(values, item.controller, 2, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    kicker: kicker(mana("{3}")),
    abilities: &[
        triggered(THIS_ENTERS, two_tapped_copies, "When this artifact enters, if it was kicked, create two tapped tokens that are copies of this artifact.")
            .condition(was_kicked),
        mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color."),
    ],
    ..oracle::SKYCLAVE_RELIC
};
