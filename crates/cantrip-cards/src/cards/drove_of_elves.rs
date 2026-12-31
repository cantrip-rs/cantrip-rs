use cantrip_api::*;
use cantrip_mechanics::lands;
use cantrip_oracle as oracle;

/// "Drove of Elves's power and toughness are each equal to the number of green permanents you control." (CR 604.3, 613.4a):
/// characteristic-defining, so it applies in every zone. Counts the battlefield permanents of its controller that are green, the
/// color read through its words so a text-changing effect that changes "green" changes the count (CR 612.2).
fn power_and_toughness_are_green_permanents_you_control(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let green = q.words(source).color(Color::Green);
    let n = lands::count_you_control(q, source, &|c| c.colors.has(green));
    chars.power = Some(n);
    chars.toughness = Some(n);
}

pub static CARD: CardDef = CardDef {
    statics: &[
        characteristic_defining(
            Layer::PtDefine,
            power_and_toughness_are_green_permanents_you_control,
            "Drove of Elves's power and toughness are each equal to the number of green permanents you control.",
        )
        .lost_pt(0, 0),
    ],
    ..oracle::DROVE_OF_ELVES
};
