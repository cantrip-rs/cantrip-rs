use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature gains flying." The change lasts indefinitely (CR 611.2a, 613.1f): a layer 6 keyword for as long as the object
/// stays the object it is (CR 400.7), not until end of turn.
fn gains_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::AddKeywords(Keywords::of(&[Keyword::Flying])), Duration::Indefinite);
    Ok(())
}

/// "This creature loses flying." The change lasts indefinitely (CR 611.2a, 613.1f), as `gains_flying` does.
fn loses_flying(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_effect(item.object, item.object, EffectKind::LoseKeywords(Keywords::of(&[Keyword::Flying])), Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(cost("{0}"), gains_flying, "{0}: This creature gains flying."),
        ability(cost("{0}"), loses_flying, "{0}: This creature loses flying."),
        ability(cost("{3}{U}{U}"), effects::this_phases_out, "{3}{U}{U}: This creature phases out."),
    ],
    ..oracle::MIST_DRAGON
};
