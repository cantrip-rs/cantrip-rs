use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever another nontoken Elf or Berserker you control dies" (CR 700.4, 603.10a, 111.7, 205.3, 612): a permanent other than this
/// one that was not a token and had either subtype, as it last was on the battlefield, under the controller it last had. One that is
/// both is one death and triggers once.
fn another_nontoken_elf_or_berserker_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::Another, event, |q, old| {
        let words = q.words(me.source);
        let chars = q.chars(old);
        !q.obj(old).token && (chars.has_subtype(words.subtype(Subtype::Elf)) || chars.has_subtype(words.subtype(Subtype::Berserker)))
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_nontoken_elf_or_berserker_dies),
        effects::draw_a_card_and_lose_1_life,
        "Whenever another nontoken Elf or Berserker you control dies, you draw a card and you lose 1 life.",
    )],
    ..oracle::SKEMFAR_AVENGER
};
