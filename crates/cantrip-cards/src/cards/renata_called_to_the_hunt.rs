use cantrip_api::*;
use cantrip_mechanics::{devotion, replacements};
use cantrip_oracle as oracle;

/// "Renata's power is equal to your devotion to green" (CR 604.3, 700.5, layer 7a): a characteristic-defining ability counting the {G}
/// in the mana costs of permanents its controller controls, the color word read through the words of Renata's text (CR 612).
fn power_is_devotion_to_green(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let green = ColorSet::of(q.words(source).color(Color::Green));
    chars.power = Some(devotion::devotion_in_layers(q, q.controller(source), green) as i32);
}

/// "Each other creature you control enters ..." (CR 614.1c, 614.12): another permanent about to enter under Renata's controller that
/// would be a creature there, card or token. Renata is not on the battlefield as she enters, nor are creatures entering with her.
fn another_creature_enters_under_you(q: &dyn Query, asker: &Asker, proposal: &Proposal) -> bool {
    matches!(proposal, Proposal::ZoneChange(z)
        if z.to.is(ZoneKind::Battlefield)
            && z.object != asker.source
            && z.controller == asker.controller
            && q.chars(z.object).is(CardType::Creature))
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(Layer::PtDefine, power_is_devotion_to_green, "Renata's power is equal to your devotion to green.").lost_pt(0, 3)],
    replacements: &[replacement(
        ReplacementKind::ZoneChange,
        another_creature_enters_under_you,
        replacements::enters_with_an_additional_plus_one_counter,
        "puts an additional +1/+1 counter on it",
    )],
    ..oracle::RENATA_CALLED_TO_THE_HUNT
};
