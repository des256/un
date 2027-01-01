# The Genus

## Phases

### 1. Agile Editing of the Genus

`genus/` contains clear and concise `.md` files with a natural language description of everything. Some parts (the APIs, traits, enums, etc.) are already described as code, and some parts are natural language. `genus/` is edited by humans and frontier AI.

### 2. Skeleton Check

The `.rs` files in `genus/` form a skeleton that must be valid Rust on its own. `tools/check-skeleton.sh` checks formatting, compiles the skeleton in debug and release, and lints it. This phase involves no AI and changes nothing; if it fails, we go back to phase 1.

### 3. Normalization

Once the description is good enough, we normalize it with a prompt. This removes redundancies, globally optimize it somewhat, and make sure everything is clear.

### 4. Task Allocation

Here we take the diff between the current state and the previous state, and turn that diff into specific development tasks for lower-tier AI models.

### 5. Development

The lower-tier AI models execute the tasks in the right order, possibly in parallel where applicable.

### 6. Integration and Feedback

Once done, integration tests are run and feedback is produced back to `genus/` (something light have come up during actual development that needs reconsidering in the design).

## Ownership

The `.rs` files in `genus/` are human-reviewed and define the API contracts: AI may draft and change them while the genus is being edited (phase 1), and a human reviews every such change before it is committed. Later phases only read them. The `.md` files are human + AI.

## Terms

Terms are scoped like Rust names. A term used by a single crate is defined in that crate's `crate.md` under a `## Terms` heading, and a bare use of it inside that crate's files means that crate's definition. Outside the crate, the term is qualified with the crate name (like "log backend"). `genus/glossary.md` holds only process terms and terms that several crates must use with the same meaning; a term moves there only when a second crate actually needs it.

## ID assignment

IDs are formatted as `[<rust path>.<number>]`, where the rust path is the full path of the artifact (like `log::Log::fatal`, `std::path::Path`, or `mem::Buffer::init`). IDs are assigned during normalization.
