<!-- the script href goes to the right one somehow, there is no method or tests page,
it's always this page with all the variables, the href knows the most recent one somehow -->

<script lang="ts">
    import AppSidebar from "$lib/components/app-sidebar.svelte";
    import * as Breadcrumb from "$lib/components/ui/breadcrumb/index.js";
    import { Separator } from "$lib/components/ui/separator/index.js";
    import * as Sidebar from "$lib/components/ui/sidebar/index.js";

    import { page } from "$app/state";

    const method_name = page.params.method_name;
    const platform_name = page.params.platform_name;
    const test_index = page.params.test_index;
    const variant_index = page.params.variant_index;

    let messageToggles = $state(/* ??? */); // index of messages in the tree: [1, 1, 3, 1, 2...]
    let messageArray = $state([]); // packs a lot of data in the order of the messagee, probably [{data}, {data}]

    async function array_build(event: Event) {
        event.preventDefault(); // what does this do?

        messageArray.push(await invoke("array_build", { messageToggles }));
    }
</script>

<Sidebar.Provider style="--sidebar-width: 350px;">
    <AppSidebar />
    <Sidebar.Inset>
        <header class="bg-background sticky top-0 flex shrink-0 items-center gap-2 border-b p-4">
            <Sidebar.Trigger class="-ms-1" />
            <Separator orientation="vertical" class="me-2 data-[orientation=vertical]:h-4" />
            <Breadcrumb.Root>
                <Breadcrumb.List>
                    <Breadcrumb.Item class="hidden md:block">
                        <Breadcrumb.Link href="/script">Script</Breadcrumb.Link>
                    </Breadcrumb.Item>
                    <Breadcrumb.Separator class="hidden md:block" />
                    <Breadcrumb.Item class="hidden md:block">
                        <Breadcrumb.Link href="/script/{method_name}">{method_name}</Breadcrumb.Link>
                    </Breadcrumb.Item>
                    <Breadcrumb.Separator class="hidden md:block" />
                    <Breadcrumb.Item class="hidden md:block">
                        <Breadcrumb.Link href="/script/{method_name}/{platform_name}">{platform_name}</Breadcrumb.Link>
                    </Breadcrumb.Item>
                    <Breadcrumb.Separator class="hidden md:block" />
                    <Breadcrumb.Item class="hidden md:block">
                        <Breadcrumb.Link href="/script/{method_name}/{platform_name}/{test_index}">{test_index}</Breadcrumb.Link>
                    </Breadcrumb.Item>
                    <Breadcrumb.Separator class="hidden md:block" />
                    <Breadcrumb.Item>
                        <Breadcrumb.Page>{variant_index}</Breadcrumb.Page>
                    </Breadcrumb.Item>
                </Breadcrumb.List>
            </Breadcrumb.Root>
        </header>
        <div class="flex flex-1 flex-col gap-4 p-4"></div>
    </Sidebar.Inset>
</Sidebar.Provider>
