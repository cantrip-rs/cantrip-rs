use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Another nontoken artifact creature or Vehicle you control enters" (CR 603.6a): "nontoken" is read with both, so a Vehicle token
/// draws nothing.
fn another_nontoken_artifact_creature_or_vehicle(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::ZoneChange { new, to, .. } = event else { return None };
    let entered = *new;
    if entered == me.source || !to.is(ZoneKind::Battlefield) || q.controller(entered) != me.controller || q.obj(entered).token {
        return None;
    }
    let chars = q.chars(entered);
    let wanted = (chars.is(CardType::Artifact) && chars.is(CardType::Creature)) || chars.has_subtype(Subtype::Vehicle);
    if wanted { Fired::about(Target::Object(entered)) } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_nontoken_artifact_creature_or_vehicle),
        |g, item| effects::draw(g, item, 1),
        "Fabricator Claw Array \u{2014} Whenever another nontoken artifact creature or Vehicle you control enters, draw a card.",
    )],
    ..oracle::CANOPTEK_SPYDER
};
