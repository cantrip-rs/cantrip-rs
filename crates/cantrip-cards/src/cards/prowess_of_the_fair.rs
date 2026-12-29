use cantrip_api::*;
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever another nontoken Elf is put into your graveyard from the battlefield" (CR 603.10a, 400.3): a permanent that was an
/// Elf, of any type, and no token as it last was, other than this one (CR 109.5: "another"), going to the graveyard of this
/// ability's controller, who is its owner. "Elf" is read through this card's words (CR 612). This enchantment leaving at the
/// same time still sees it (ruling 2007-10-01).
fn another_nontoken_elf_put_into_your_graveyard(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let elf = q.words(me.source).subtype(Subtype::Elf);
    triggers::dying_into_your_graveyard(q, me, event, |q, old| old != me.source && !q.obj(old).token && q.chars(old).has_subtype(elf))?;
    Fired::PLAIN
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_nontoken_elf_put_into_your_graveyard),
        tokens::may_create_an_elf_warrior,
        "Whenever another nontoken Elf is put into your graveyard from the battlefield, you may create a 1/1 green Elf Warrior creature token.",
    )],
    ..oracle::PROWESS_OF_THE_FAIR
};

pub static EXTRA: &[&CardDef] = &[&tokens::ELF_WARRIOR];
