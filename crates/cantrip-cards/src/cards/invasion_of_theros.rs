use cantrip_api::select::{Choice, SelectFn, Verdict};
use cantrip_api::*;
use cantrip_mechanics::{effects, library, select, triggers};
use cantrip_oracle as oracle;

fn aura_god_or_demigod(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let words = q.words(choice.source);
    let wanted = [Subtype::Aura, Subtype::God, Subtype::Demigod].map(|subtype| words.subtype(subtype));
    Verdict::each(choice, |card| wanted.iter().any(|&subtype| q.chars(card).has_subtype(subtype)))
}

/// "An Aura, God, or Demigod card" (CR 205.3), which a search may leave unfound (CR 701.23b).
const AURA_GOD_OR_DEMIGOD_CARD: Selection =
    Selection::of(select::up_to(1), &[select::part(&(aura_god_or_demigod as SelectFn), 0, "")]).called("Aura, God, or Demigod");

/// "Search your library for an Aura, God, or Demigod card, reveal it, put it into your hand, then shuffle." (CR 701.23a)
fn find_one(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::find_to_hand(g, item.controller, item.object, AURA_GOD_OR_DEMIGOD_CARD, true)?;
    Ok(())
}

/// "As long as you control at least three other enchantments" (CR 611.3a), Ephara alone being affected.
fn itself_with_three_other_enchantments(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, _: &Chars) -> bool {
    source == affected
        && q.state()
            .battlefield()
            .iter()
            .filter(|&&id| id != source && q.controller(id) == q.controller(source) && q.chars(id).is(CardType::Enchantment))
            .count()
            >= 3
}

fn have_lifelink_and_indestructible(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.keywords = chars.keywords.with(Keyword::Lifelink).with(Keyword::Indestructible);
}

/// "Whenever another enchantment you control enters" (CR 603.6a): any but Ephara, one entering with Ephara among them.
fn another_enchantment_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    triggers::enchantment_you_control_enters(q, me, event).filter(|fired| fired.subject != Target::Object(me.source))
}

pub static BACK: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        itself_with_three_other_enchantments,
        have_lifelink_and_indestructible,
        "Ephara has lifelink and indestructible as long as you control at least three other enchantments.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_enchantment_you_control_enters),
        |g, item| effects::draw(g, item, 1),
        "Whenever another enchantment you control enters, draw a card.",
    )],
    ..oracle::EPHARA_EVER_SHELTERING
};

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        find_one,
        "When this Siege enters, search your library for an Aura, God, or Demigod card, reveal it, put it into your hand, then shuffle.",
    )],
    back: Some(&BACK),
    ..oracle::INVASION_OF_THEROS
};
