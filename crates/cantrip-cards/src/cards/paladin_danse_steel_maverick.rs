use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Each creature you control that's an artifact or Human gains indestructible until end of turn." (CR 611.2c): those that are as this
/// resolves, and no creature that enters later.
fn artifacts_and_humans_gain_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let human = g.words(item.object).subtype(Subtype::Human);
    effects::creatures_you_control_where_gain(g, item, &[Keyword::Indestructible], |g, id| {
        let chars = g.chars(id);
        chars.is(CardType::Artifact) || chars.has_subtype(human)
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        EXILE_THIS,
        artifacts_and_humans_gain_indestructible,
        "Exile Paladin Danse: Each creature you control that's an artifact or Human gains indestructible until end of turn.",
    )],
    ..oracle::PALADIN_DANSE_STEEL_MAVERICK
};
