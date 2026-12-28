use cantrip_api::*;
use cantrip_mechanics::{devotion, effects, triggers};
use cantrip_oracle as oracle;

/// "Daxos's toughness is equal to your devotion to white" (CR 604.3, 700.5, layer 7a): a characteristic-defining ability,
/// in every zone, counting the {W} among the mana costs of permanents its controller controls, the color word read through
/// Daxos's text (CR 612).
fn toughness_is_devotion_to_white(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let white = ColorSet::of(q.words(source).color(Color::White));
    chars.toughness = Some(devotion::devotion_in_layers(q, q.controller(source), white) as i32);
}

/// "Whenever another creature you control enters or dies" (CR 603.2, 603.6a, 603.10a): either event of another creature of
/// yours, the dying one looked back on.
fn another_creature_you_control_enters_or_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::another_creature_you_control_enters(q, me, event).or_else(|| triggers::another_creature_you_control_dies(q, me, event))
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(Layer::PtDefine, toughness_is_devotion_to_white, "Daxos's toughness is equal to your devotion to white.").lost_pt(2, 0)],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_creature_you_control_enters_or_dies),
        |g, item| effects::gain_life(g, item, 1),
        "Whenever another creature you control enters or dies, you gain 1 life.",
    )],
    ..oracle::DAXOS_BLESSED_BY_THE_SUN
};
