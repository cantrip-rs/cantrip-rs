use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever a noncreature source you control deals damage" (CR 120.2, 603.2c): any damage, combat or not (0 is none, CR 120.8), dealt by a
/// source its controller controlled as it dealt the damage, which was not a creature then. The source is the subject, so
/// all the damage one source deals at once is one trigger with the total (`sums_per_subject`), and each source has its own.
fn noncreature_source_you_control_deals_damage(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, controller, .. } = event else { return None };
    if *controller == asker.controller && !q.chars(*source).is(CardType::Creature) {
        return Fired::about(Target::Object(*source));
    }
    None
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::DAMAGE, noncreature_source_you_control_deals_damage),
            effects::gain_matched_damage_life,
            "Whenever a noncreature source you control deals damage, you gain that much life.",
        )
        .sums_per_subject()
        .damage_amount(),
    ],
    ..oracle::TAMANOA
};
