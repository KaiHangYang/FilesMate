#include <windows.h>
#include <shlobj.h>
#include <exdisp.h>
#include <propvarutil.h>
#include <new>
// A short-lived STA shell window for the registered folder invocation.
// Explorer delivers the child PIDL separately from the folder command line.
class Selection final : public IWebBrowserApp, public IServiceProvider, public IShellBrowser, public IShellView {
    LONG refs = 1;
public:
    HWND hwnd = nullptr;
    PIDLIST_ABSOLUTE parent = nullptr;
    wchar_t name[256] = {};
    STDMETHODIMP QueryInterface(REFIID id, void** out) override {
        *out = nullptr;
        if (id == IID_IUnknown || id == IID_IDispatch || id == IID_IWebBrowserApp || id == IID_IWebBrowser) *out = static_cast<IDispatch*>(this);
        if (id == IID_IServiceProvider) *out = static_cast<IServiceProvider*>(this);
        if (id == IID_IShellBrowser || id == IID_IOleWindow) *out = static_cast<IShellBrowser*>(this);
        if (id == IID_IShellView) *out = static_cast<IShellView*>(this);
        if (!*out) return E_NOINTERFACE;
        AddRef();
        return S_OK;
    }
    STDMETHODIMP_(ULONG) AddRef() override { return InterlockedIncrement(&refs); }
    STDMETHODIMP_(ULONG) Release() override {
        ULONG n = InterlockedDecrement(&refs);
        if (!n) { ILFree(parent); delete this; }
        return n;
    }
    STDMETHODIMP QueryService(REFGUID service, REFIID id, void** out) override {
        if (service == IID_IFolderView || service == SID_STopLevelBrowser || service == SID_SShellBrowser)
            return QueryInterface(id, out);
        *out = nullptr;
        return E_NOINTERFACE;
    }
    STDMETHODIMP GetWindow(HWND* out) override { *out = hwnd; return S_OK; }
    STDMETHODIMP QueryActiveShellView(IShellView** out) override {
        return QueryInterface(IID_PPV_ARGS(out));
    }
    STDMETHODIMP SelectItem(PCUITEMID_CHILD child, SVSIF flags) override {
        if (!child || !(flags & SVSI_SELECT) || name[0]) return S_OK;
        PWSTR leaf = nullptr;
        if (!ILIsChild(child)) return E_INVALIDARG;
        auto full = ILCombine(parent, child);
        if (!full) return E_OUTOFMEMORY;
        HRESULT hr = SHGetNameFromIDList(full, SIGDN_PARENTRELATIVEPARSING, &leaf);
        ILFree(full);
        if (FAILED(hr)) return hr;
        if (wcslen(leaf) < ARRAYSIZE(name)) wcscpy_s(name, leaf);
        CoTaskMemFree(leaf);
        return S_OK;
    }
#define STUB(method, params) STDMETHODIMP method params override { return E_NOTIMPL; }
    STUB(GetTypeInfoCount,(UINT*))
    STUB(GetTypeInfo,(UINT,LCID,ITypeInfo**))
    STUB(GetIDsOfNames,(REFIID,LPOLESTR*,UINT,LCID,DISPID*))
    STUB(Invoke,(DISPID,REFIID,LCID,WORD,DISPPARAMS*,VARIANT*,EXCEPINFO*,UINT*))
    STUB(ContextSensitiveHelp,(BOOL))
    STUB(InsertMenusSB,(HMENU,LPOLEMENUGROUPWIDTHS))
    STUB(SetMenuSB,(HMENU,HOLEMENU,HWND))
    STUB(RemoveMenusSB,(HMENU))
    STUB(SetStatusTextSB,(LPCOLESTR))
    STUB(EnableModelessSB,(BOOL))
    STUB(TranslateAcceleratorSB,(MSG*,WORD))
    STUB(BrowseObject,(PCUIDLIST_RELATIVE,UINT))
    STUB(GetViewStateStream,(DWORD,IStream**))
    STUB(GetControlWindow,(UINT,HWND*))
    STUB(SendControlMsg,(UINT,UINT,WPARAM,LPARAM,LRESULT*))
    STUB(OnViewWindowActive,(IShellView*))
    STUB(SetToolbarItems,(LPTBBUTTON,UINT,UINT))
    STUB(TranslateAccelerator,(MSG*))
    STUB(EnableModeless,(BOOL))
    STUB(UIActivate,(UINT))
    STUB(Refresh,())
    STUB(CreateViewWindow,(IShellView*,LPCFOLDERSETTINGS,IShellBrowser*,RECT*,HWND*))
    STUB(DestroyViewWindow,())
    STUB(GetCurrentInfo,(LPFOLDERSETTINGS))
    STUB(AddPropertySheetPages,(DWORD,LPFNADDPROPSHEETPAGE,LPARAM))
    STUB(SaveViewState,())
    STUB(GetItemObject,(UINT,REFIID,void**))
    STDMETHODIMP get_HWND(SHANDLE_PTR* out) override { *out = (SHANDLE_PTR)hwnd; return S_OK; }
    STUB(Navigate,(BSTR,VARIANT*,VARIANT*,VARIANT*,VARIANT*))
    STUB(Refresh2,(VARIANT*))
    STUB(ClientToWindow,(int*,int*))
    STUB(PutProperty,(BSTR,VARIANT))
    STUB(GetProperty,(BSTR,VARIANT*))
    STUB(GoBack,())
    STUB(GoForward,())
    STUB(GoHome,())
    STUB(GoSearch,())
    STUB(Stop,())
    STUB(Quit,())
    STUB(get_Application,(IDispatch**))
    STUB(get_Parent,(IDispatch**))
    STUB(get_Container,(IDispatch**))
    STDMETHODIMP get_Document(IDispatch** out) override { return QueryInterface(IID_PPV_ARGS(out)); }
    STUB(get_TopLevelContainer,(VARIANT_BOOL*))
    STUB(get_Busy,(VARIANT_BOOL*))
    STUB(get_Visible,(VARIANT_BOOL*))
    STUB(put_Visible,(VARIANT_BOOL))
    STUB(get_StatusBar,(VARIANT_BOOL*))
    STUB(put_StatusBar,(VARIANT_BOOL))
    STUB(get_MenuBar,(VARIANT_BOOL*))
    STUB(put_MenuBar,(VARIANT_BOOL))
    STUB(get_FullScreen,(VARIANT_BOOL*))
    STUB(put_FullScreen,(VARIANT_BOOL))
    STUB(get_Type,(BSTR*))
    STUB(get_LocationName,(BSTR*))
    STUB(get_LocationURL,(BSTR*))
    STUB(get_Name,(BSTR*))
    STUB(get_FullName,(BSTR*))
    STUB(get_Path,(BSTR*))
    STUB(get_StatusText,(BSTR*))
    STUB(put_StatusText,(BSTR))
    STUB(get_Left,(long*))
    STUB(put_Left,(long))
    STUB(get_Top,(long*))
    STUB(put_Top,(long))
    STUB(get_Width,(long*))
    STUB(put_Width,(long))
    STUB(get_Height,(long*))
    STUB(put_Height,(long))
    STUB(get_ToolBar,(int*))
    STUB(put_ToolBar,(int))
#undef STUB
};

// A path string is reparsed by ShellWindows and can lose the filesystem
// identity of a redirected known folder. Register each distinct PIDL as
// bytes, with a separate HWND/cookie, sharing one STA and one deadline.
static Selection* register_folder(IShellWindows* windows, PIDLIST_ABSOLUTE id, long& cookie) {
    auto view = new(std::nothrow) Selection;
    if (!view) { ILFree(id); return nullptr; }
    view->parent = id;
    view->hwnd = CreateWindowExW(WS_EX_TOOLWINDOW, L"STATIC", L"", WS_POPUP,
        0, 0, 0, 0, nullptr, nullptr, nullptr, nullptr);
    VARIANT location = {}, root = {};
    if (view->hwnd && SUCCEEDED(InitVariantFromBuffer(id, ILGetSize(id), &location))) {
        long pending = 0;
        HRESULT hr = windows->RegisterPending(GetCurrentThreadId(), &location, &root, SWC_BROWSER, &pending);
        VariantClear(&location);
        if (SUCCEEDED(hr)) {
            hr = windows->Register(view, HandleToLong(view->hwnd), SWC_BROWSER, &cookie);
            if (FAILED(hr) || pending != cookie) windows->Revoke(pending);
            if (SUCCEEDED(hr)) return view;
        }
    }
    if (view->hwnd) DestroyWindow(view->hwnd);
    view->Release();
    return nullptr;
}

static void listen(IShellWindows* windows, const wchar_t* folder, wchar_t* result, DWORD wait) {
    PIDLIST_ABSOLUTE ids[3] = { ILCreateFromPathW(folder) };
    SHParseDisplayName(folder, nullptr, &ids[1], 0, nullptr);
    PWSTR downloads = nullptr;
    if (SUCCEEDED(SHGetKnownFolderPath(FOLDERID_Downloads, KF_FLAG_DONT_VERIFY, nullptr, &downloads))) {
        if (CompareStringOrdinal(downloads, -1, folder, -1, TRUE) == CSTR_EQUAL)
            SHGetKnownFolderIDList(FOLDERID_Downloads, 0, nullptr, &ids[2]);
        CoTaskMemFree(downloads);
    }
    Selection* views[ARRAYSIZE(ids)] = {};
    long cookies[ARRAYSIZE(ids)] = {};
    unsigned count = 0;
    for (auto id : ids) {
        if (!id) continue;
        bool duplicate = false;
        for (unsigned i = 0; i < count; ++i)
            if (ILIsEqual(views[i]->parent, id)) duplicate = true;
        if (duplicate) { ILFree(id); continue; }
        views[count] = register_folder(windows, id, cookies[count]);
        if (views[count]) ++count;
    }
    DWORD start = GetTickCount();
    while (count && !result[0] && GetTickCount() - start < wait) {
        MSG msg;
        MsgWaitForMultipleObjects(0, nullptr, FALSE, 15, QS_ALLINPUT);
        if (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) DispatchMessageW(&msg);
        for (unsigned i = 0; i < count; ++i) {
            if (views[i]->name[0]) {
                wcscpy_s(result, 256, views[i]->name);
                break;
            }
        }
    }
    for (unsigned i = 0; i < count; ++i) {
        windows->Revoke(cookies[i]);
        DestroyWindow(views[i]->hwnd);
        views[i]->Release();
    }
}

extern "C" void fm_shell_select(const wchar_t* folder, wchar_t* result, DWORD wait) {
    if (FAILED(OleInitialize(nullptr))) return;
    IShellWindows* windows = nullptr;
    if (SUCCEEDED(CoCreateInstance(CLSID_ShellWindows, nullptr, CLSCTX_LOCAL_SERVER, IID_PPV_ARGS(&windows)))) {
        listen(windows, folder, result, wait);
        windows->Release();
    }
    OleUninitialize();
}
