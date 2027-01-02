use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Swarm of Rats's power is equal to the number of Rats you control." (CR 604.3, 208.2a, layer 7a): counted in every zone,
/// itself among them while it is a Rat its controller controls, "Rat" read through the words of the text (CR 612.2).
fn power_is_rats_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let rat = q.words(source).subtype(Subtype::Rat);
    chars.power = Some(lands::count_you_control(q, source, &|c| c.has_subtype(rat)));
}

pub static CARD: CardDef = CardDef {
    statics: &[characteristic_defining(
        Layer::PtDefine,
        power_is_rats_you_control,
        "Swarm of Rats's power is equal to the number of Rats you control.",
    )
    .lost_pt(0, 1)],
    ..oracle::SWARM_OF_RATS
};
