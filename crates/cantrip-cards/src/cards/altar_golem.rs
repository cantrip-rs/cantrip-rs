use cantrip_api::*;
use cantrip_mechanics::{effects, untapped_creature_you_control};
use cantrip_oracle as oracle;

/// "Altar Golem's power and toughness are each equal to the number of creatures on the battlefield." (CR 604.3, layer 7a): every player's
/// creatures, this Golem included, since it is a creature while it is on the battlefield.
fn creatures_on_the_battlefield(q: &dyn LayerQuery, _source: ObjectId, chars: &mut Chars) {
    let n = q.state().battlefield().iter().filter(|&&id| q.chars(id).is(CardType::Creature)).count() as i32;
    chars.power = Some(n);
    chars.toughness = Some(n);
}

pub static CARD: CardDef = CardDef {
    // Trample (CR 702.19) comes from the oracle JSON; this override replaces the keyword list, so it is restated here with
    // "This creature doesn't untap during your untap step." (CR 502.3).
    keywords: Keywords::of(&[Keyword::Trample, Keyword::DoesNotUntap]),
    statics: &[characteristic_defining(
        Layer::PtDefine,
        creatures_on_the_battlefield,
        "Altar Golem's power and toughness are each equal to the number of creatures on the battlefield.",
    )
    .lost_pt(0, 0)],
    // "Tap five untapped creatures you control: Untap this creature." (CR 602.2, 118.3, 701.26)
    abilities: &[ability(
        Cost::tap_untapped(5, untapped_creature_you_control),
        effects::untap_self,
        "Tap five untapped creatures you control: Untap this creature.",
    )],
    ..oracle::ALTAR_GOLEM
};
