use cantrip_api::*;
use cantrip_mechanics::statics::{have_vigilance, your_creatures};
use cantrip_mechanics::{effects, select, targets};
use cantrip_oracle as oracle;

/// "{T}: Surveil 1." as a definition of its own, printed on no card: the ability Tocasia gives each creature its controller
/// controls (CR 613.1f). The creature it is given to is its source, so "{T}" taps that creature.
pub static SURVEIL: CardDef = CardDef {
    name: "Tocasia, Dig Site Mentor (surveil ability)",
    abilities: &[ability(TAP, |g, item| effects::surveil(g, item, 1), "{T}: Surveil 1.")],
    ..CardDef::BLANK
};

/// The definition the layer names when it grants the surveil ability, so the registry holds it (CR 613.1f).
pub static EXTRA: &[&CardDef] = &[&SURVEIL];

/// Gives the affected creature the ability `SURVEIL` prints, as its own (CR 613.1f, layer 6, CR 113.2c).
fn grant_surveil(view: &dyn LayerQuery, _: ObjectId, affected: ObjectId, chars: &mut Chars) {
    chars.grant_ability_from(AbilityRef { card: view.cards().id_of(&SURVEIL), index: 0 }, affected);
}

pub static CARD: CardDef = CardDef {
    statics: &[
        // "Creatures you control have vigilance" (CR 613.1f, layer 6), the creatures being those its controller controls, itself
        // among them.
        static_ability(Layer::Ability, your_creatures, have_vigilance, "Creatures you control have vigilance."),
        // "... and \"{T}: Surveil 1.\"" (CR 613.1f, layer 6), each creature given the surveil ability of its own.
        static_ability_for_each(Layer::Ability, your_creatures, grant_surveil, "Creatures you control have \"{T}: Surveil 1.\""),
    ],
    abilities: &[ability(
        cost("{2}{G}{G}{W}{W}{U}{U}").and(EXILE_THIS),
        effects::return_targets_to_battlefield,
        "{2}{G}{G}{W}{W}{U}{U}, Exile this card from your graveyard: Return any number of target artifact cards with total mana value 10 or less from your graveyard to the battlefield. Activate only as a sorcery.",
    )
    .targets(&[TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::ARTIFACT_CARD_IN_YOUR_GRAVEYARD }
        .together(select::total_mana_value_at_most(10))
        .labelled("Artifact cards from your graveyard to return to the battlefield")])
    .from(ZoneKind::Graveyard)
    .sorcery_speed()],
    ..oracle::TOCASIA_DIG_SITE_MENTOR
};
