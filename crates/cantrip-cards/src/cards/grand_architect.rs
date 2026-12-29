use cantrip_api::*;
use cantrip_mechanics::{statics, targets, untapped_creature_you_control};
use cantrip_oracle as oracle;

/// "Target artifact creature becomes blue until end of turn." (CR 105.3, 611.2a): blue alone; the word is read through the text
/// (CR 612.2).
fn becomes_blue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let blue = g.words(item.object).color(Color::Blue);
    g.add_effect(item.object, creature, EffectKind::SetColors(ColorSet::of(blue)), Duration::EndOfTurn);
    Ok(())
}

/// "Tap an untapped blue creature you control" (CR 118.3, 612.2): no {T} symbol, so one that came under control this turn may be
/// tapped (CR 302.6), this creature too.
fn untapped_blue_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    untapped_creature_you_control(q, asker, id) && q.chars(id).colors.has(q.words(asker.source).color(Color::Blue))
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_creatures_of_color_you_control::<{ Color::Blue as u8 }>,
        statics::plus_pt::<1, 1>,
        "Other blue creatures you control get +1/+1.",
    )],
    abilities: &[
        ability(cost("{U}"), becomes_blue, "{U}: Target artifact creature becomes blue until end of turn.").targets(&[targets::ARTIFACT_CREATURE]),
        mana_ability(
            tap_untapped(1, untapped_blue_creature_you_control),
            add_n(Mana::C, 2).only_for(ManaRestriction::ARTIFACT_SPELLS_OR_ABILITIES_OF_ARTIFACTS),
            "Tap an untapped blue creature you control: Add {C}{C}. Spend this mana only to cast artifact spells or activate abilities of artifacts.",
        ),
    ],
    ..oracle::GRAND_ARCHITECT
};
