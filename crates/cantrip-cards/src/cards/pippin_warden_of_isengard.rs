use cantrip_api::*;
use cantrip_mechanics::targets::filters;
use cantrip_mechanics::{effects, partner_with, tokens};
use cantrip_oracle as oracle;

/// "Other creatures you control get +3/+3 and gain haste until end of turn." (CR 611.2c, 702.10): the creatures Pippin's controller
/// controls other than Pippin, as the ability resolves, and none that enter later (the helper's set is fixed then).
fn pump_others_and_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_other_creatures_you_control_and_gain(g, item, 3, 3, &[Keyword::Haste]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        partner_with!(
            "Merry, Warden of Isengard",
            "Partner with Merry, Warden of Isengard (When this creature enters, target player may put Merry into their hand from their library, then shuffle.)"
        ),
        // "{1}, {T}: Create a Food token." (CR 111.10b): one Food for the controller, as the ability resolves.
        ability(cost("{1}, {T}"), tokens::create_a_food_token, "{1}, {T}: Create a Food token."),
        // "{T}, Sacrifice four Foods" (CR 602.2b, 701.21a): exactly four Foods, of any kind of Food, sacrificed as the cost. "Activate only
        // as a sorcery" (CR 602.5d): the ability can be activated only at sorcery speed.
        ability(
            cost("{T}").and(sacrifice(4, filters::food)),
            pump_others_and_haste,
            "{T}, Sacrifice four Foods: Other creatures you control get +3/+3 and gain haste until end of turn. Activate only as a sorcery.",
        )
        .sorcery_speed(),
    ],
    ..oracle::PIPPIN_WARDEN_OF_ISENGARD
};
