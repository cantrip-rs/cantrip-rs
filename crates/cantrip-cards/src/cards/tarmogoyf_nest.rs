use cantrip_api::*;
use cantrip_mechanics::{attach, statics, targets, tokens};
use cantrip_oracle as oracle;

/// "Create a Tarmogoyf token." A token created by name has the characteristics of the Oracle card of that name (CR 111.11, and the
/// card's ruling): Tarmogoyf's own definition, its size and its mana cost among them. The reminder text is no rules text (CR
/// 207.2a), so a text change of this card's changes nothing of it.
fn create_a_tarmogoyf(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &super::tarmogoyf::CARD, 1, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::LAND),
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted land has \"{1}{G}, {T}: Create a Tarmogoyf token.\" (It's a {1}{G} Lhurgoyf creature with \"Tarmogoyf's power is equal to the number of card types among cards in all graveyards and its toughness is equal to that number plus 1.\")",
    )],
    delayed: &[ability(cost("{1}{G}, {T}"), create_a_tarmogoyf, "{1}{G}, {T}: Create a Tarmogoyf token.")],
    ..oracle::TARMOGOYF_NEST
};
